// Copyright © SixtyFPS GmbH <info@slint.dev>
// SPDX-License-Identifier: GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0

//! Drawing a window's items into a [`vello::Scene`] without a surface, so that
//! another wgpu-based renderer can composite a Slint UI into its own frame.

use std::cell::RefCell;
use std::rc::Rc;

use anyrender_vello::VelloScenePainter;
use i_slint_core::item_tree::ItemTreeWeak;
use i_slint_core::platform::PlatformError;
use i_slint_core::window::{WindowAdapter, WindowInner};

use crate::itemrenderer::AnyrenderItemRenderer;
use crate::{ImageConversionCache, SharedImageData, window_background_color};

/// Draws the items of the window behind `window_adapter` into a new
/// [`vello::Scene`].
///
/// The scene covers the window item's logical size times the window's scale
/// factor (so it is in logical pixels at the default scale factor of 1). It
/// starts with the window's solid background color, if any. A zero-sized
/// window yields an empty scene.
///
/// The caches are created per call. Callers rendering every frame keep the
/// window's own renderer for anything that needs caching across frames.
pub fn render_window_to_scene(
    window_adapter: &Rc<dyn WindowAdapter>,
) -> Result<::vello::Scene, PlatformError> {
    let window = window_adapter.window();
    let window_inner = WindowInner::from_pub(window);
    let scale_factor = window.scale_factor();

    // The window item's geometry is what `WindowEvent::Resized` sets; the
    // adapter's size may still be a default in headless embedding.
    let (logical_width, logical_height) = window_inner
        .window_item()
        .map(|w| {
            let w = w.as_pin_ref();
            (w.width().get(), w.height().get())
        })
        .unwrap_or_else(|| {
            let size = window.size();
            (size.width as f32 / scale_factor, size.height as f32 / scale_factor)
        });
    let width = (logical_width * scale_factor).round() as u32;
    let height = (logical_height * scale_factor).round() as u32;

    let mut scene = ::vello::Scene::new();
    if width == 0 || height == 0 {
        return Ok(scene);
    }

    scene.fill(
        peniko::Fill::NonZero,
        kurbo::Affine::IDENTITY,
        window_background_color(window_inner),
        None,
        &kurbo::Rect::new(0., 0., width as f64, height as f64),
    );

    let image_cache = RefCell::new(ImageConversionCache::default());
    let item_image_cache =
        i_slint_core::item_rendering::ItemCache::<Option<SharedImageData>>::default();
    let text_layout_cache = crate::sharedparley::TextLayoutCache::default();

    let mut painter = VelloScenePainter::new(&mut scene);
    window_inner
        .draw_contents(|components, post_render| -> Result<(), PlatformError> {
            let mut item_renderer = AnyrenderItemRenderer::new_with_initial_transform(
                &mut painter,
                width,
                height,
                window,
                &image_cache,
                &item_image_cache,
                &text_layout_cache,
                kurbo::Affine::IDENTITY,
            );
            for (component, origin) in components {
                if let Some(component) = ItemTreeWeak::upgrade(component) {
                    i_slint_core::item_rendering::render_component_items(
                        &component,
                        &mut item_renderer,
                        *origin,
                        window_adapter,
                    );
                }
            }
            post_render(&mut item_renderer);
            Ok(())
        })
        .unwrap_or(Ok(()))?;
    drop(painter);
    Ok(scene)
}
