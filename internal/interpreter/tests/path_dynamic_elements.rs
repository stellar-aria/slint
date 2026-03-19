// Copyright © SixtyFPS GmbH <info@slint.dev>
// SPDX-License-Identifier: GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0

//! `for` and `if` path elements inside a `Path` (slint-ui/slint#754), as the interpreter
//! evaluates them.

use i_slint_backend_testing::ElementRoot;
use i_slint_core::graphics::{PathData, PathElement};
use i_slint_core::model::{ModelRc, VecModel};
use i_slint_core::items::{ItemRc, Path};
use slint_interpreter::{Compiler, ComponentInstance, Value};

const SOURCE: &str = r#"
    export component TestCase inherits Window {
        width: 100px;
        height: 100px;
        in property <[float]> points: [10, 20, 30];
        in property <bool> show-extra: false;

        Path {
            stroke: black;
            stroke-width: 1px;
            MoveTo { x: 0; y: 0; }
            for pt[i] in root.points : LineTo {
                x: pt;
                y: i;
            }
            if root.show-extra : LineTo { x: 99; y: 99; }
            Close {}
        }
    }
"#;

fn compile() -> ComponentInstance {
    i_slint_backend_testing::init_no_event_loop();
    let result =
        spin_on::spin_on(Compiler::default().build_from_source(SOURCE.into(), Default::default()));
    assert!(!result.has_errors(), "{:?}", result.diagnostics().collect::<Vec<_>>());
    result.component("TestCase").expect("component should compile").create().unwrap()
}

/// The elements of the first `Path` item in the tree.
fn path_elements(instance: &ComponentInstance) -> Vec<PathElement> {
    fn find(item: ItemRc) -> Option<ItemRc> {
        if item.downcast::<Path>().is_some() {
            return Some(item);
        }
        let mut child = item.first_child();
        while let Some(c) = child {
            if let Some(found) = find(c.clone()) {
                return Some(found);
            }
            child = c.next_sibling();
        }
        None
    }
    let item = find(ItemRc::new_root(instance.item_tree())).expect("a Path item");
    let path = item.downcast::<Path>().unwrap();
    match path.as_pin_ref().elements() {
        PathData::Elements(elements) => elements.iter().cloned().collect(),
        other => panic!("expected PathData::Elements, got {other:?}"),
    }
}

fn line_to_points(elements: &[PathElement]) -> Vec<(f32, f32)> {
    elements
        .iter()
        .filter_map(|e| match e {
            PathElement::LineTo(l) => Some((l.x, l.y)),
            _ => None,
        })
        .collect()
}

#[test]
fn for_items_repeat_with_model_data_and_index() {
    let instance = compile();
    let elements = path_elements(&instance);
    assert_eq!(elements.len(), 5, "MoveTo + 3 LineTo + Close: {elements:?}");
    assert!(matches!(elements[0], PathElement::MoveTo(_)));
    assert!(matches!(elements[4], PathElement::Close));
    assert_eq!(line_to_points(&elements), vec![(10., 0.), (20., 1.), (30., 2.)]);
}

#[test]
fn if_item_follows_its_condition() {
    let instance = compile();
    instance.set_property("show-extra", Value::Bool(true)).unwrap();
    let elements = path_elements(&instance);
    assert_eq!(elements.len(), 6, "{elements:?}");
    assert_eq!(line_to_points(&elements).last(), Some(&(99., 99.)));
}

#[test]
fn for_items_follow_model_changes() {
    let instance = compile();
    let points: Vec<Value> = vec![Value::Number(7.)];
    instance
        .set_property("points", Value::Model(ModelRc::new(VecModel::from(points))))
        .unwrap();
    let elements = path_elements(&instance);
    assert_eq!(line_to_points(&elements), vec![(7., 0.)]);
}
