//! Outbound OLE file drags (`IDataObject` + `IDropSource` over `CF_HDROP`).

use std::cell::Cell;
use std::mem::ManuallyDrop;
use std::os::windows::ffi::OsStrExt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use windows::Win32::Foundation::{
    DATA_S_SAMEFORMATETC, DRAGDROP_S_CANCEL, DRAGDROP_S_DROP, DRAGDROP_S_USEDEFAULTCURSORS,
    DV_E_FORMATETC, HGLOBAL, POINT,
};
use windows::Win32::System::Com::{
    DATADIR_GET, DVASPECT_CONTENT, FORMATETC, IAdviseSink, IDataObject, IDataObject_Impl,
    IEnumFORMATETC, IEnumFORMATETC_Impl, IEnumSTATDATA, STGMEDIUM, STGMEDIUM_0, TYMED_HGLOBAL,
};
use windows::Win32::System::Memory::{
    GMEM_MOVEABLE, GMEM_ZEROINIT, GlobalAlloc, GlobalLock, GlobalUnlock,
};
use windows::Win32::System::Ole::{
    CF_HDROP, DROPEFFECT, DROPEFFECT_COPY, DoDragDrop, IDropSource, IDropSource_Impl,
    OleInitialize, OleUninitialize,
};
use windows::Win32::System::SystemServices::{MK_LBUTTON, MK_RBUTTON, MODIFIERKEYS_FLAGS};
use windows::Win32::UI::Shell::DROPFILES;
use windows::core::{BOOL, Error, HRESULT, Ref, Result, implement};

const S_OK: HRESULT = HRESULT(0);
const S_FALSE: HRESULT = HRESULT(1);
const E_NOTIMPL: HRESULT = HRESULT(0x8000_4001u32 as i32);
const E_INVALIDARG: HRESULT = HRESULT(0x8007_0057u32 as i32);

/// True while an OLE drag started by this process is in progress.
static DRAG_ACTIVE: AtomicBool = AtomicBool::new(false);

/// Clears the flag even if the drag thread panics.
struct DragActiveGuard;

impl DragActiveGuard {
    fn new() -> Self {
        DRAG_ACTIVE.store(true, Ordering::SeqCst);
        Self
    }
}

impl Drop for DragActiveGuard {
    fn drop(&mut self) {
        DRAG_ACTIVE.store(false, Ordering::SeqCst);
    }
}

/// Prevents a drop of our own outbound drag from being imported back.
pub(crate) fn is_file_drag_active() -> bool {
    DRAG_ACTIVE.load(Ordering::SeqCst)
}

fn format_matches(format: &FORMATETC) -> bool {
    format.cfFormat == CF_HDROP.0
        && (format.tymed & TYMED_HGLOBAL.0 as u32) != 0
        && format.dwAspect == DVASPECT_CONTENT.0
        && format.lindex == -1
}

/// Builds a `CF_HDROP` buffer: a `DROPFILES` header followed by UTF-16 paths,
/// each NUL-terminated and the list double-NUL-terminated.
fn build_hdrop_buffer(paths: &[PathBuf]) -> Vec<u8> {
    let header = DROPFILES {
        pFiles: size_of::<DROPFILES>() as u32,
        pt: POINT::default(),
        fNC: BOOL::from(false),
        fWide: BOOL::from(true),
    };
    let mut wide: Vec<u16> = Vec::new();
    for path in paths {
        wide.extend(path.as_os_str().encode_wide());
        wide.push(0);
    }
    if wide.is_empty() {
        wide.push(0);
    }
    wide.push(0);

    let mut buffer = Vec::with_capacity(size_of::<DROPFILES>() + wide.len() * 2);
    buffer.extend_from_slice(unsafe {
        std::slice::from_raw_parts(&raw const header as *const u8, size_of::<DROPFILES>())
    });
    buffer.extend_from_slice(unsafe {
        std::slice::from_raw_parts(wide.as_ptr() as *const u8, wide.len() * 2)
    });
    buffer
}

fn hglobal_from_bytes(bytes: &[u8]) -> Result<HGLOBAL> {
    unsafe {
        let hglobal = GlobalAlloc(GMEM_MOVEABLE | GMEM_ZEROINIT, bytes.len())?;
        let ptr = GlobalLock(hglobal);
        if ptr.is_null() {
            let _ = windows::Win32::Foundation::GlobalFree(Some(hglobal));
            return Err(Error::from_hresult(
                windows::Win32::Foundation::E_OUTOFMEMORY,
            ));
        }
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr as *mut u8, bytes.len());
        let _ = GlobalUnlock(hglobal);
        Ok(hglobal)
    }
}

fn hdrop_format() -> FORMATETC {
    FORMATETC {
        cfFormat: CF_HDROP.0,
        ptd: std::ptr::null_mut(),
        dwAspect: DVASPECT_CONTENT.0,
        lindex: -1,
        tymed: TYMED_HGLOBAL.0 as u32,
    }
}

#[implement(IDataObject)]
struct FileDataObject {
    paths: Vec<PathBuf>,
}

impl IDataObject_Impl for FileDataObject_Impl {
    fn GetData(&self, format_in: *const FORMATETC) -> Result<STGMEDIUM> {
        let Some(format) = (unsafe { format_in.as_ref() }) else {
            return Err(Error::from_hresult(E_INVALIDARG));
        };
        if !format_matches(format) {
            return Err(Error::from_hresult(DV_E_FORMATETC));
        }
        let buffer = build_hdrop_buffer(&self.paths);
        let hglobal = hglobal_from_bytes(&buffer)?;
        Ok(STGMEDIUM {
            tymed: TYMED_HGLOBAL.0 as u32,
            u: STGMEDIUM_0 { hGlobal: hglobal },
            pUnkForRelease: ManuallyDrop::new(None),
        })
    }

    fn GetDataHere(&self, _: *const FORMATETC, _: *mut STGMEDIUM) -> Result<()> {
        Err(Error::from_hresult(E_NOTIMPL))
    }

    fn QueryGetData(&self, format: *const FORMATETC) -> HRESULT {
        let Some(format) = (unsafe { format.as_ref() }) else {
            return E_INVALIDARG;
        };
        if format_matches(format) {
            S_OK
        } else {
            DV_E_FORMATETC
        }
    }

    fn GetCanonicalFormatEtc(
        &self,
        format_in: *const FORMATETC,
        format_out: *mut FORMATETC,
    ) -> HRESULT {
        if format_in.is_null() || format_out.is_null() {
            return E_INVALIDARG;
        }
        let mut canonical = unsafe { *format_in };
        canonical.ptd = std::ptr::null_mut();
        unsafe { format_out.write(canonical) };
        DATA_S_SAMEFORMATETC
    }

    fn SetData(&self, _: *const FORMATETC, _: *const STGMEDIUM, _: BOOL) -> Result<()> {
        Err(Error::from_hresult(E_NOTIMPL))
    }

    fn EnumFormatEtc(&self, direction: u32) -> Result<IEnumFORMATETC> {
        if direction == DATADIR_GET.0 as u32 {
            Ok(FormatEnumerator::new(vec![hdrop_format()]).into())
        } else {
            Err(Error::from_hresult(E_NOTIMPL))
        }
    }

    fn DAdvise(&self, _: *const FORMATETC, _: u32, _: Ref<IAdviseSink>) -> Result<u32> {
        Err(Error::from_hresult(E_NOTIMPL))
    }

    fn DUnadvise(&self, _: u32) -> Result<()> {
        Err(Error::from_hresult(E_NOTIMPL))
    }

    fn EnumDAdvise(&self) -> Result<IEnumSTATDATA> {
        Err(Error::from_hresult(E_NOTIMPL))
    }
}

#[implement(IEnumFORMATETC)]
struct FormatEnumerator {
    formats: Vec<FORMATETC>,
    index: Cell<usize>,
}

impl FormatEnumerator {
    fn new(formats: Vec<FORMATETC>) -> Self {
        Self {
            formats,
            index: Cell::new(0),
        }
    }
}

impl IEnumFORMATETC_Impl for FormatEnumerator_Impl {
    fn Next(&self, count: u32, out: *mut FORMATETC, fetched: *mut u32) -> HRESULT {
        if out.is_null() && count > 0 {
            return E_INVALIDARG;
        }
        let start = self.index.get();
        let mut taken = 0u32;
        for i in 0..count as usize {
            let Some(format) = self.formats.get(start + i) else {
                break;
            };
            if !out.is_null() {
                unsafe { out.add(i).write(*format) };
            }
            taken += 1;
        }
        self.index.set(start + taken as usize);
        if !fetched.is_null() {
            unsafe { fetched.write(taken) };
        }
        if taken == count { S_OK } else { S_FALSE }
    }

    fn Skip(&self, count: u32) -> Result<()> {
        let start = self.index.get();
        let next = (start + count as usize).min(self.formats.len());
        self.index.set(next);
        if next - start == count as usize {
            Ok(())
        } else {
            Err(Error::from_hresult(S_FALSE))
        }
    }

    fn Reset(&self) -> Result<()> {
        self.index.set(0);
        Ok(())
    }

    fn Clone(&self) -> Result<IEnumFORMATETC> {
        Ok(FormatEnumerator {
            formats: self.formats.clone(),
            index: Cell::new(self.index.get()),
        }
        .into())
    }
}

#[implement(IDropSource)]
struct FileDropSource;

impl IDropSource_Impl for FileDropSource_Impl {
    fn QueryContinueDrag(&self, escape_pressed: BOOL, key_state: MODIFIERKEYS_FLAGS) -> HRESULT {
        if escape_pressed.as_bool() || key_state.contains(MK_RBUTTON) {
            return DRAGDROP_S_CANCEL;
        }
        if !key_state.contains(MK_LBUTTON) {
            return DRAGDROP_S_DROP;
        }
        S_OK
    }

    fn GiveFeedback(&self, _: DROPEFFECT) -> HRESULT {
        DRAGDROP_S_USEDEFAULTCURSORS
    }
}

/// Starts an OLE file drag on its own STA thread and returns immediately.
///
/// `DoDragDrop` runs off the GPUI thread so it neither blocks nor re-enters the
/// platform message loop; OLE takes over the mouse for the duration.
pub(crate) fn start_file_drag(paths: Vec<PathBuf>) -> bool {
    if paths.is_empty() {
        return false;
    }
    std::thread::Builder::new()
        .name("gpui-ole-drag".into())
        .spawn(move || unsafe {
            if OleInitialize(None).is_err() {
                return;
            }
            let _active = DragActiveGuard::new();
            {
                let data_object: IDataObject = FileDataObject { paths }.into();
                let drop_source: IDropSource = FileDropSource.into();
                let mut effect = DROPEFFECT_COPY;
                let _ = DoDragDrop(&data_object, &drop_source, DROPEFFECT_COPY, &raw mut effect);
            }
            OleUninitialize();
        })
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
    use windows::Win32::System::Memory::GlobalSize;
    use windows::Win32::System::Ole::ReleaseStgMedium;

    fn utf16_units(buffer: &[u8], offset: usize) -> Vec<u16> {
        buffer[offset..]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_ne_bytes(*c))
            .collect()
    }

    #[test]
    fn hdrop_buffer_has_wide_header_and_double_null_terminator() {
        let paths = [PathBuf::from("C:\\a.txt"), PathBuf::from("D:\\b.png")];
        let buffer = build_hdrop_buffer(&paths);
        let header = unsafe { &*(buffer.as_ptr() as *const DROPFILES) };
        assert_eq!(header.pFiles as usize, size_of::<DROPFILES>());
        assert!(header.fWide.as_bool());
        assert!(!header.fNC.as_bool());

        let mut expected: Vec<u16> = Vec::new();
        for path in &paths {
            expected.extend(path.as_os_str().encode_wide());
            expected.push(0);
        }
        expected.push(0);
        assert_eq!(utf16_units(&buffer, header.pFiles as usize), expected);
    }

    #[test]
    fn empty_hdrop_buffer_still_has_double_null() {
        let buffer = build_hdrop_buffer(&[]);
        let header = unsafe { &*(buffer.as_ptr() as *const DROPFILES) };
        assert_eq!(utf16_units(&buffer, header.pFiles as usize), vec![0, 0]);
    }

    #[test]
    fn data_object_serves_hdrop_medium_and_enumerates_formats() {
        unsafe {
            let initialized = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();

            let paths = vec![PathBuf::from("C:\\x.txt")];
            let object: IDataObject = FileDataObject {
                paths: paths.clone(),
            }
            .into();

            let mut wrong = hdrop_format();
            wrong.cfFormat = 1;
            assert_eq!(object.QueryGetData(&wrong), DV_E_FORMATETC);
            let mut wrong_tymed = hdrop_format();
            wrong_tymed.tymed = 0;
            assert_eq!(object.QueryGetData(&wrong_tymed), DV_E_FORMATETC);

            let format = hdrop_format();
            assert_eq!(object.QueryGetData(&format), S_OK);

            let mut medium = object.GetData(&format).expect("GetData");
            assert_eq!(medium.tymed, TYMED_HGLOBAL.0 as u32);
            let expected = build_hdrop_buffer(&paths);
            let hglobal = medium.u.hGlobal;
            let ptr = GlobalLock(hglobal);
            assert!(!ptr.is_null());
            let size = GlobalSize(hglobal);
            let got = std::slice::from_raw_parts(ptr as *const u8, size);
            assert!(size >= expected.len());
            assert_eq!(&got[..expected.len()], expected.as_slice());
            let _ = GlobalUnlock(hglobal);
            ReleaseStgMedium(&mut medium);

            let enumerator = object.EnumFormatEtc(DATADIR_GET.0 as u32).expect("enum");
            let mut out = [FORMATETC::default(); 1];
            let mut fetched = 0u32;
            assert_eq!(enumerator.Next(&mut out, Some(&mut fetched)), S_OK);
            assert_eq!(fetched, 1);
            assert_eq!(out[0].cfFormat, CF_HDROP.0);
            assert_eq!(enumerator.Next(&mut out, Some(&mut fetched)), S_FALSE);

            enumerator.Reset().expect("reset");
            let cloned = enumerator.Clone().expect("clone");
            assert_eq!(cloned.Next(&mut out, Some(&mut fetched)), S_OK);

            if initialized {
                CoUninitialize();
            }
        }
    }
}
