//! Compile the same fullscreen vertex, lens adapter and effects used by WGPU.
use naga::{
    back::msl,
    valid::{Capabilities, ValidationFlags, Validator},
};
use std::{fs, path::Path};

pub fn generate(dir: &Path) -> String {
    let mut wgsl = String::new();
    for name in ["fullscreen", "glass", "lens", "aura"] {
        let path = dir.join(format!("{name}.wgsl"));
        println!("cargo:rerun-if-changed={}", path.display());
        wgsl.push_str(&fs::read_to_string(path).expect("read Vitra shader"));
        wgsl.push('\n');
    }
    let module = naga::front::wgsl::parse_str(&wgsl)
        .unwrap_or_else(|e| panic!("{}", e.emit_to_string(&wgsl)));
    let info = Validator::new(ValidationFlags::all(), Capabilities::empty())
        .validate(&module)
        .unwrap_or_else(|e| panic!("{}", e.emit_to_string(&wgsl)));
    let mut options = msl::Options {
        lang_version: (2, 2),
        fake_missing_bindings: false,
        ..Default::default()
    };
    for entry in &module.entry_points {
        let mut map = msl::EntryPointResources::default();
        for (_, global) in module.global_variables.iter() {
            let Some(binding) = global.binding else {
                continue;
            };
            let mut target = msl::BindTarget::default();
            match binding.binding {
                0 => target.texture = Some(0),
                1 => target.sampler = Some(msl::BindSamplerTarget::Resource(0)),
                2 | 3 => {
                    target.buffer = Some(binding.binding as u8);
                    let naga::TypeInner::Struct { span, .. } = module.types[global.ty].inner else {
                        panic!("expected effect uniform")
                    };
                    assert_eq!(span, if binding.binding == 2 { 352 } else { 64 });
                }
                _ => panic!("Unexpected Vitra binding"),
            }
            map.resources.insert(binding, target);
        }
        options.per_entry_point_map.insert(entry.name.clone(), map);
    }
    let (source, reflection) =
        msl::write_string(&module, &info, &options, &Default::default()).expect("emit Metal");
    for (entry, name) in module.entry_points.iter().zip(reflection.entry_point_names) {
        assert_eq!(name.expect("Metal entry point"), entry.name);
    }
    source
}
