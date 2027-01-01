include!("interface_core.rs");

buffer_data! {
    gpui::Quad => "Quad",
    gpui::Shadow => "Shadow",
    gpui::Underline => "Underline",
    gpui::MonochromeSprite => "MonochromeSprite",
    gpui::SubpixelSprite => "SubpixelSprite",
    gpui::PolychromeSprite => "PolychromeSprite",
}

pub const SCENE_STORAGE_ABI: &[StorageAbi] = &[
    storage_abi::<gpui::Quad>(),
    storage_abi::<gpui::Shadow>(),
    storage_abi::<gpui::Underline>(),
    storage_abi::<gpui::MonochromeSprite>(),
    storage_abi::<gpui::SubpixelSprite>(),
    storage_abi::<gpui::PolychromeSprite>(),
];

macro_rules! render_layout {
    ($ty:ty, $name:literal, $($field:ident),+ $(,)?) => {
        gpui::SceneBufferLayout {
            name: $name,
            size: std::mem::size_of::<$ty>(),
            fields: &[$((stringify!($field), std::mem::offset_of!($ty, $field))),+],
        }
    };
}

#[doc(hidden)]
pub const RENDER_BUFFER_LAYOUTS: &[gpui::SceneBufferLayout] = &[
    render_layout!(
        super::common::GlobalUniforms,
        "GlobalUniforms",
        viewport_size,
        premultiplied_alpha,
        padding
    ),
    render_layout!(
        super::common::FontRasterizationUniforms,
        "FontRasterizationUniforms",
        gamma_ratios,
        grayscale_enhanced_contrast,
        subpixel_enhanced_contrast,
        uses_blue_green_red_subpixel_order,
        padding
    ),
    render_layout!(
        super::surface::SurfaceUniforms,
        "SurfaceUniforms",
        bounds,
        content_mask,
        color_format,
        opacity,
        padding0,
        padding1,
        padding2,
        padding3,
        padding4,
        padding5
    ),
    render_layout!(
        super::blur::BlurUniforms,
        "BlurUniforms",
        bounds,
        content_mask,
        corner_radii,
        direction,
        standard_deviation,
        opacity,
        sample_count,
        sample_step,
        composite_clip,
        downsample_mode,
        source_size,
        target_size,
        corner_smoothing,
        padding0,
        padding1,
        padding2
    ),
    render_layout!(crate::path_types::PathSprite, "PathSprite", bounds),
    render_layout!(
        crate::path_types::PathRasterizationVertex,
        "PathRasterizationVertex",
        xy_position,
        curve_position,
        color,
        bounds
    ),
];
