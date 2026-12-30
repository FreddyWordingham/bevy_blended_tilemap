//! Compile the fragment shader and execute its WESL helpers without a GPU.

use std::{array, collections::HashMap, sync::LazyLock};

use bevy::sprite_render::MATERIAL_2D_BIND_GROUP_INDEX;
use naga::{
    AddressSpace, Module, ResourceBinding, ShaderStage, StructMember, TypeInner,
    front::wgsl,
    valid::{Capabilities, ValidationFlags, Validator},
};
use wesl::syntax::{Expression, TranslationUnit};

const BLENDING: &str = include_str!("../src/shaders/blending.wesl");
const NOISE: &str = include_str!("../src/shaders/noise.wesl");
const FRAGMENT: &str = include_str!("../src/shaders/blended_tilemap.wesl");

const EMPTY: u32 = u16::MAX as u32;
const CENTER: [f32; 2] = [0.5; 2];

fn compile_fragment() -> Module {
    // Provide the portion of Bevy's vertex output consumed by the fragment.
    // The offscreen test exercises the full Bevy material pipeline.
    let root = "package::shaders::blended_tilemap";
    let constants = format!("const MATERIAL_BIND_GROUP = {MATERIAL_2D_BIND_GROUP_INDEX};");
    let mut resolver = wesl::resolver::VirtualResolver::new();
    for (path, source) in [
        (root, FRAGMENT),
        ("package::shaders::blending", BLENDING),
        ("package::shaders::noise", NOISE),
        ("constants", constants.as_str()),
        (
            "bevy_sprite_render::mesh2d::vertex_output",
            "struct VertexOutput { @location(2) uv: vec2<f32>, }",
        ),
    ] {
        resolver.add_module(path.parse().unwrap(), source.into());
    }
    let options = wesl::CompileOptions {
        visibility: false, // Match Bevy's shader cache.
        ..Default::default()
    };
    let wgsl = wesl::compile(&root.parse().unwrap(), &options, &resolver)
        .unwrap_or_else(|error| panic!("{}", error.diagnostic().render_plain()))
        .to_string();
    // Some valid WESL names conflict with WGSL after lowering.
    let module = wgsl::parse_str(&wgsl).unwrap_or_else(|error| panic!("{}", error.emit_to_string(&wgsl)));
    Validator::new(ValidationFlags::all(), Capabilities::empty())
        .validate(&module)
        .unwrap_or_else(|error| panic!("{}", error.emit_to_string(&wgsl)));
    module
}

#[test]
fn fragment_compiles_to_valid_wgsl() {
    let module = compile_fragment();
    assert!(
        module
            .entry_points
            .iter()
            .any(|entry| entry.stage == ShaderStage::Fragment && entry.name == "fragment")
    );
}

#[test]
fn material_uniform_places_noise_at_the_next_16_byte_boundary() {
    fn layout(members: &[StructMember]) -> Vec<(&str, u32)> {
        members
            .iter()
            .map(|field| (field.name.as_deref().unwrap(), field.offset))
            .collect()
    }

    // Check the compiled shader's byte layout against the material's binding contract.
    // A shader can be valid WGSL even when two same-typed fields are swapped.
    let module = compile_fragment();
    let binding = ResourceBinding {
        group: u32::try_from(MATERIAL_2D_BIND_GROUP_INDEX).unwrap(),
        binding: 3,
    };
    let (_, params) = module
        .global_variables
        .iter()
        .find(|(_, var)| var.binding == Some(binding))
        .expect("missing tilemap uniform at material binding 3");
    assert_eq!(params.space, AddressSpace::Uniform);

    let TypeInner::Struct { members, span } = &module.types[params.ty].inner else {
        panic!("expected a tilemap uniform struct");
    };
    assert_eq!(*span, 32);
    assert_eq!(
        layout(members),
        [("chunk_origin", 0), ("alpha_cutoff", 8), ("blend_width", 12), ("noise", 16)]
    );
    let TypeInner::Struct { members, span } = &module.types[members[3].ty].inner else {
        panic!("expected a nested noise uniform");
    };
    assert_eq!(*span, 16);
    assert_eq!(
        layout(members),
        [("seed", 0), ("amplitude", 4), ("frequency", 8), ("octaves", 12)]
    );
}

fn evaluate<const N: usize>(shader: &TranslationUnit, expression: &str) -> [f32; N] {
    let call: Expression = expression.parse().expect("valid WESL function call");
    let (result, _) = wesl::exec(&call, shader, HashMap::new(), HashMap::new());
    let vector = result
        .unwrap_or_else(|err| panic!("failed to evaluate {expression} ({err:?})"))
        .expect("shader function returned void")
        .unwrap_vec();
    assert_eq!(vector.n(), N, "unexpected size for {expression}");
    array::from_fn(|i| vector[i].unwrap_literal_ref().unwrap_f32())
}

fn weights([sw, se, nw, ne]: [u32; 4], [x, y]: [f32; 2], width: f32) -> [f32; 4] {
    static SHADER: LazyLock<TranslationUnit> = LazyLock::new(|| BLENDING.parse().unwrap());
    evaluate(
        &SHADER,
        &format!("blend_weights(vec4<u32>({sw}u, {se}u, {nw}u, {ne}u), vec2<f32>({x:?}, {y:?}), {width:?}f)"),
    )
}

fn check(actual: [f32; 4], expected: [f32; 4]) {
    assert!(
        actual.into_iter().zip(expected).all(|(a, b)| (a - b).abs() < 1e-5),
        "expected {expected:?}, got {actual:?}"
    );
}

#[test]
fn balanced_junctions() {
    check(weights([4, 5, 4, 5], [0.5, 0.0], 0.3), [0.5, 0.5, 0., 0.]);
    check(
        weights([1, 1, 2, 3], [0.5, 2. / 3.], 0.3),
        [1. / 6., 1. / 6., 1. / 3., 1. / 3.],
    );
    check(weights([4, 5, 6, 7], CENTER, 0.3), [0.25; 4]);
}

#[test]
fn narrower_transitions_favor_the_stronger_terrain() {
    let edge = |width| weights([3, 4, 3, 4], [0.4, 0.0], width);
    check(edge(1.0), [9. / 13., 4. / 13., 0., 0.]);
    check(edge(0.5), [0.8, 0.2, 0., 0.]);
    check(edge(0.1), [1., 0., 0., 0.]);
}

#[test]
fn terrain_coverage_combines_before_sharpening_and_preserves_each_samples_share() {
    // At this corner, three samples of terrain 8 outweigh one of terrain 9.
    check(weights([8, 8, 8, 9], CENTER, 1.), [0.3, 0.3, 0.3, 0.1]);
    check(weights([8, 8, 8, 9], CENTER, 0.3), [1. / 3., 1. / 3., 1. / 3., 0.]);
    // Equal group coverage.
    // Within each group, the left sample has 3x the influence.
    check(weights([8, 8, 9, 9], [0.25, 0.5], 0.3), [0.375, 0.125, 0.375, 0.125]);
}

#[test]
fn hard_edges_choose_one_terrain_and_break_ties_in_input_order() {
    check(weights([7, 3, 5, 1], CENTER, 0.), [1., 0., 0., 0.]);
    check(weights([7, 3, 7, 3], CENTER, 0.), [0.5, 0., 0.5, 0.]);
    check(weights([7, 3, 3, 1], [0.4; 2], 0.), [0., 0.5, 0.5, 0.]);
}

#[test]
fn empty_tiles_contribute_no_coverage() {
    for width in [0., 0.3, 1.] {
        check(weights([EMPTY; 4], CENTER, width), [0.; 4]);
        check(weights([EMPTY, EMPTY, 2, EMPTY], [0.9, 0.1], width), [0., 0., 1., 0.]);
    }
}

#[test]
fn valid_samples_produce_finite_normalized_weights() {
    for ids in [[0, 1, 2, 3], [2, 3, 3, 2], [1; 4], [7, 7, 9, EMPTY]] {
        for fraction in [[0.; 2], CENTER, [0.13, 0.91], [0.99, 0.999]] {
            for width in [0.0, 1e-8, 0.3, 1.0] {
                let w = weights(ids, fraction, width);
                assert!(
                    w.iter().all(|&v| v.is_finite() && v >= 0.) && (w.iter().sum::<f32>() - 1.).abs() < 1e-5,
                    "{ids:?} at {fraction:?}, width {width}: {w:?}"
                );
            }
        }
    }
}

fn displacement([x, y]: [f32; 2], octaves: u32, seed: u32) -> [f32; 2] {
    static SHADER: LazyLock<TranslationUnit> = LazyLock::new(|| NOISE.parse().unwrap());
    evaluate(
        &SHADER,
        &format!("displacement(vec2<f32>({x:?}, {y:?}), 1.0f, {octaves}u, {seed}u)"),
    )
}

#[test]
fn displacement_is_deterministic_and_bounded() {
    let point = [-3.125, 7.25];
    let sample = displacement(point, 3, 42);
    assert_eq!(sample, displacement(point, 3, 42));
    assert_ne!(sample, displacement(point, 3, 43));
    assert_ne!(sample, displacement(point, 1, 42));
    assert_ne!(sample[0], sample[1]);

    // The one-tile halo relies on both coordinates staying within unit range before applying the maximum displacement amplitude of 0.49 tiles.
    for position in [point, [0.0; 2], [0.75, -2.875], [-32.5, -0.25]] {
        for octaves in [1, 3, 6] {
            let offset = displacement(position, octaves, 0);
            assert!(
                offset.iter().all(|v| (-1.0..=1.0).contains(v)),
                "out of bounds at {position:?} with {octaves} octaves: {offset:?}"
            );
        }
    }
}

#[test]
fn noise_is_continuous_across_negative_and_zero_lattice_boundaries() {
    // At unit frequency, integer coordinates lie on lattice boundaries at every octave.
    for axis in 0..2 {
        for boundary in [-1.0, 0.0] {
            let mut point = [-0.25, 0.75];
            point[axis] = boundary;
            let center = displacement(point, 3, 42);
            for delta in [-1e-4, 1e-4] {
                point[axis] = boundary + delta;
                let nearby = displacement(point, 3, 42);
                assert!(
                    nearby.iter().zip(center).all(|(a, b)| (a - b).abs() < 1e-4),
                    "noise jumped near {point:?} from {center:?} to {nearby:?}"
                );
            }
        }
    }
}
