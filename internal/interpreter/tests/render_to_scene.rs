// Copyright © SixtyFPS GmbH <info@slint.dev>
// SPDX-License-Identifier: GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0

//! `ComponentInstance::render_to_scene`: drawing a component into a `vello::Scene`
//! without a window surface, for embedding Slint UIs in another wgpu renderer.

#![cfg(feature = "renderer-vello")]

use i_slint_core::api::LogicalSize;
use i_slint_core::platform::WindowEvent;
use slint_interpreter::{ComponentHandle, Compiler, ComponentInstance};

/// Compiles and instantiates component `T`. Call `i_slint_backend_testing::init_no_event_loop()`
/// once per test first.
fn compile(code: &str) -> ComponentInstance {
    let result =
        spin_on::spin_on(Compiler::default().build_from_source(code.into(), Default::default()));
    assert!(!result.has_errors(), "{:?}", result.diagnostics().collect::<Vec<_>>());
    result.component("T").expect("component should compile").create().unwrap()
}

fn path_count(scene: &slint_interpreter::vello::Scene) -> u32 {
    scene.encoding().n_paths
}

#[test]
fn render_to_scene_draws_component() {
    i_slint_backend_testing::init_no_event_loop();
    let empty = compile("export component T inherits Window { width: 100px; height: 50px; }");
    let with_rect = compile(
        "export component T inherits Window { width: 100px; height: 50px; Rectangle { background: red; } }",
    );
    let empty_scene = empty.render_to_scene().unwrap();
    let rect_scene = with_rect.render_to_scene().unwrap();
    assert!(path_count(&empty_scene) >= 1, "the window background is filled");
    assert!(
        path_count(&rect_scene) > path_count(&empty_scene),
        "the rectangle adds a path: {} vs {}",
        path_count(&rect_scene),
        path_count(&empty_scene)
    );
}

#[test]
fn render_to_scene_zero_sized_window_is_empty() {
    i_slint_backend_testing::init_no_event_loop();
    let instance = compile("export component T { Rectangle { background: red; } }");
    instance.window().dispatch_event(WindowEvent::Resized { size: LogicalSize::new(0., 0.) });
    let scene = instance.render_to_scene().unwrap();
    assert_eq!(path_count(&scene), 0);
}
