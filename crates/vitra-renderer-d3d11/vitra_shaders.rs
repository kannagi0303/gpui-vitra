//! Lower Vitra's shared WGSL to the shader model used by GPUI's D3D11 pipeline.
use naga::back::hlsl;
use std::{fs, path::Path, process::Command};

fn translate(path: &str, aura: bool) -> (String, Option<String>) {
    println!("cargo:rerun-if-changed={path}");
    let source = fs::read_to_string(path).expect("read Vitra WGSL");
    let module = naga::front::wgsl::parse_str(&source)
        .unwrap_or_else(|error| panic!("{}", error.emit_to_string_with_path(&source, path)));
    let info = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::empty(),
    )
    .validate(&module)
    .unwrap_or_else(|error| panic!("{path}: {}", error.emit_to_string(&source)));
    if aura {
        let (_, block) = module
            .global_variables
            .iter()
            .find(|(_, v)| v.space == naga::AddressSpace::Uniform)
            .expect("missing Aura uniforms");
        assert_eq!(
            block.binding.as_ref().map(|b| (b.group, b.binding)),
            Some((0, 2))
        );
        let naga::TypeInner::Struct { members, span } = &module.types[block.ty].inner else {
            panic!("missing Aura uniforms")
        };
        assert_eq!(*span, 352);
        assert_eq!(members.len(), 22);
        for (index, member) in members.iter().enumerate() {
            assert_eq!(member.offset, index as u32 * 16);
        }
    }
    let options = hlsl::Options {
        shader_model: hlsl::ShaderModel::V5_0,
        ..Default::default()
    };
    let mut code = String::new();
    let reflection = hlsl::Writer::new(&mut code, &options, &Default::default())
        .write(&module, &info, None)
        .expect("translate Vitra WGSL to HLSL");
    let entry = reflection
        .entry_point_names
        .into_iter()
        .next()
        .map(|e| e.expect("fragment entry"));
    (code, entry)
}

pub fn compile(out: &Path, fxc: &Path) {
    // Glass is a library function called from GPUI's quad pixel shader.
    let (glass, _) = translate("../../shaders/glass.wgsl", false);
    fs::write(out.join("vitra_glass.hlsl"), glass).unwrap();
    for &name in super::EFFECT_SHADERS {
    let (code, entry) = translate(&format!("../../shaders/{name}.wgsl"), true);
    // SM4.1 has one static sampler, no descriptor heaps or register spaces.
    let code=if name=="gallery"{
      let (pre,tail)=code.split_once("SamplerState nagaSamplerHeap[").expect("Naga sampler heap");
      let (_,post)=tail.split_once("nagaGroup0SamplerIndexArray[1]];").expect("Gallery sampler binding");
      format!("{pre}SamplerState smooth_sampler : register(s1);{post}")
    }else{code};
    let path = out.join(format!("{name}.hlsl"));
    fs::write(&path, code).unwrap();
    let result = Command::new(fxc)
        .args([
            "/nologo",
            "/T",
            "ps_4_1",
            "/E",
            &entry.expect("Aura entry"),
            "/O3",
            "/Fo",
        ])
        .arg(out.join(format!("{name}.cso")))
        .arg(path)
        .output()
        .expect("compile Aura with Windows SDK");
    assert!(
        result.status.success(),
        "Aura shader compilation failed: {}",
        String::from_utf8_lossy(&result.stderr)
    );
}
}
