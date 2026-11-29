//! The title's level-of-detail and culling settings, set by switch: the
//! world's LOD scale (`VICTORY_LOD_SCALE`), the size under which small
//! objects are culled (`VICTORY_SMALL_CULL`) and the vehicles' LOD bias
//! (`VICTORY_VEHICLE_LOD_BIAS`). Each is a store the title's settings code
//! (+0x22434a0, executable 1.0.2.1) makes from its settings file, replaced by
//! a store of the asked value; each is left alone unless asked, and left as
//! it is where the bytes are not the expected ones.
//!
//! From ToLIManl/VIctory-Hydra ecbd78b (Stage 14 engine knobs) and its
//! Max-FPS preset 85e7e07 (LOD scale 0.25, small cull 3.5, vehicle LOD bias
//! 1.5: 21.5 against 17.5 frames a second there, RTX 3060 at 1080p).
//! Fewer, plainer objects in the distance are drawn and streamed.

use crate::resolution::Site;

/// Parses `VICTORY_LOD_SCALE` (`0.05..=1.0`, `low` 0.25, `med` 0.35, `high`
/// 0.50; `0`, `off` or `stock`: none). The title turns it into a distance:
/// `clamp(scale, 0, 1) * 950 + 50` metres.
pub fn parse_lod_scale(spec: &str) -> Option<f32> {
    let s = spec.trim();
    if s.is_empty() || s == "0" || s.eq_ignore_ascii_case("off") || s.eq_ignore_ascii_case("stock") {
        return None;
    }
    match s.to_ascii_lowercase().as_str() {
        "low" => Some(0.25),
        "med" | "medium" => Some(0.35),
        "high" => Some(0.50),
        _ => s.parse::<f32>().ok().filter(|v| v.is_finite() && (0.05..=1.0).contains(v)),
    }
}

/// Parses `VICTORY_SMALL_CULL` (`0.25..=16.0`, the title's own 1.0; higher
/// culls more small distant objects; `med` 2, `high` 3, `max` 4.5).
pub fn parse_small_cull(spec: &str) -> Option<f32> {
    let s = spec.trim();
    if s.is_empty() || s == "0" || s.eq_ignore_ascii_case("off") || s.eq_ignore_ascii_case("stock") {
        return None;
    }
    match s.to_ascii_lowercase().as_str() {
        "med" | "medium" => Some(2.0),
        "high" | "perf" => Some(3.0),
        "max" | "ultra" => Some(4.5),
        _ => s.parse::<f32>().ok().filter(|v| v.is_finite() && (0.25..=16.0).contains(v)),
    }
}

/// Parses `VICTORY_VEHICLE_LOD_BIAS` (`-2.0..=4.0`, the title's own 0).
pub fn parse_vehicle_lod_bias(spec: &str) -> Option<f32> {
    let s = spec.trim();
    if s.is_empty() || s == "0" || s.eq_ignore_ascii_case("off") || s.eq_ignore_ascii_case("stock") {
        return None;
    }
    s.parse::<f32>().ok().filter(|v| v.is_finite() && (-2.0..=4.0).contains(v))
}

/// A switch's value, said once when it does not parse.
fn asked(name: &str, parse: fn(&str) -> Option<f32>) -> Option<f32> {
    let spec = std::env::var(name).ok()?;
    let value = parse(&spec);
    let off = spec.trim().is_empty() || spec.trim() == "0";
    if value.is_none() && !off && !spec.trim().eq_ignore_ascii_case("off") && !spec.trim().eq_ignore_ascii_case("stock") {
        eprintln!("VIctory: {name}={spec} is not a value it takes: left as the title has it");
    }
    value
}

/// Where the title keeps the three settings.
pub const LOD_SCALE_GLOBAL: usize = 0xa15e200;
pub const SMALL_CULL_GLOBAL: usize = 0x684984c;
pub const VEHICLE_LOD_BIAS_GLOBAL: usize = 0x8fe0850;
/// What stores the vehicles' bias (`vmovss [+0x8fe0850], xmm0; ret`).
pub const VEHICLE_LOD_BIAS_SETTER: usize = 0x5eef340;

/// `vmovss xmm0, [rsi+0xd4]; vmovss [+0xa15e200], xmm0`, before the call
/// that turns xmm0 into the distance.
pub const LOD_SCALE: Site = Site {
    at: 0x224360a,
    what: "world LOD scale",
    bytes: &[
        0xc5, 0xfa, 0x10, 0x86, 0xd4, 0x00, 0x00, 0x00, // vmovss xmm0, [rsi+0xd4]
        0xc5, 0xfa, 0x11, 0x05, 0xe6, 0xab, 0xf1, 0x07, // vmovss [+0xa15e200], xmm0
    ],
};

/// `vmovss xmm0, [rsi+0x10c]; vmovss [+0x684984c], xmm0`.
pub const SMALL_CULL: Site = Site {
    at: 0x2243651,
    what: "small-object cull threshold",
    bytes: &[
        0xc5, 0xfa, 0x10, 0x86, 0x0c, 0x01, 0x00, 0x00, // vmovss xmm0, [rsi+0x10c]
        0xc5, 0xfa, 0x11, 0x05, 0xeb, 0x61, 0x60, 0x04, // vmovss [+0x684984c], xmm0
    ],
};

/// `vmovss xmm0, [rsi+0x184]; call +0x5eef340` (the setter).
pub const VEHICLE_LOD_BIAS: Site = Site {
    at: 0x2243720,
    what: "vehicle LOD bias",
    bytes: &[
        0xc5, 0xfa, 0x10, 0x86, 0x84, 0x01, 0x00, 0x00, // vmovss xmm0, [rsi+0x184]
        0xe8, 0x13, 0xbc, 0xca, 0x03, // call +0x5eef340
    ],
};

/// `rip`-relative displacement from the end of an instruction at `end` to
/// `target` (image offsets).
fn disp(target: usize, end: usize) -> [u8; 4] {
    ((target as i64 - end as i64) as i32).to_le_bytes()
}

/// For [`LOD_SCALE`] (16 bytes): `mov eax, scale; mov [+0xa15e200], eax;
/// vmovd xmm0, eax; nop`, so the call after it makes the distance of it.
pub fn lod_scale_code(scale: f32) -> Vec<u8> {
    let mut code = vec![0xb8];
    code.extend_from_slice(&scale.to_bits().to_le_bytes());
    code.extend_from_slice(&[0x89, 0x05]);
    code.extend_from_slice(&disp(LOD_SCALE_GLOBAL, LOD_SCALE.at + 11));
    code.extend_from_slice(&[0xc5, 0xf9, 0x6e, 0xc0, 0x90]);
    code
}

/// For [`SMALL_CULL`] (16 bytes): `mov dword [+0x684984c], threshold`, then
/// six `nop`s.
pub fn small_cull_code(threshold: f32) -> Vec<u8> {
    let mut code = vec![0xc7, 0x05];
    code.extend_from_slice(&disp(SMALL_CULL_GLOBAL, SMALL_CULL.at + 10));
    code.extend_from_slice(&threshold.to_bits().to_le_bytes());
    code.extend_from_slice(&[0x90; 6]);
    code
}

/// For [`VEHICLE_LOD_BIAS`] (13 bytes): `mov dword [+0x8fe0850], bias`, then
/// three `nop`s (what the setter would have stored).
pub fn vehicle_lod_bias_code(bias: f32) -> Vec<u8> {
    let mut code = vec![0xc7, 0x05];
    code.extend_from_slice(&disp(VEHICLE_LOD_BIAS_GLOBAL, VEHICLE_LOD_BIAS.at + 10));
    code.extend_from_slice(&bias.to_bits().to_le_bytes());
    code.extend_from_slice(&[0x90; 3]);
    code
}

/// Applies what the switches ask for; a line each in the log and on
/// standard output.
///
/// # Safety
/// The image of `size` bytes at `base` stays mapped and no thread runs its
/// code yet.
#[cfg(windows)]
pub unsafe fn apply_asked(base: usize, size: usize) {
    use crate::frame_rate::Patched;
    let mut changes: Vec<(&Site, Vec<u8>, f32)> = Vec::new();
    if let Some(v) = asked("VICTORY_LOD_SCALE", parse_lod_scale) {
        changes.push((&LOD_SCALE, lod_scale_code(v), v));
    }
    if let Some(v) = asked("VICTORY_SMALL_CULL", parse_small_cull) {
        changes.push((&SMALL_CULL, small_cull_code(v), v));
    }
    if let Some(v) = asked("VICTORY_VEHICLE_LOD_BIAS", parse_vehicle_lod_bias) {
        changes.push((&VEHICLE_LOD_BIAS, vehicle_lod_bias_code(v), v));
    }
    for (site, code, value) in changes {
        // SAFETY: the caller's promise.
        let done = unsafe { crate::resolution::write(base, size, site, &code) };
        let offset = format!("{:#x}", site.at);
        match done {
            Patched::Done => tracing::info!(site = %offset, what = site.what, value, "level of detail: patched"),
            Patched::Differs => tracing::warn!(site = %offset, what = site.what, "level of detail: not patched, the title's bytes there are not the ones expected (another build?)"),
            Patched::Failed(why) => tracing::warn!(site = %offset, what = site.what, why, "level of detail: not patched"),
        }
        println!("level of detail: {} ({value}) at title+{offset}: {done:?}", site.what);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The image offset a `rip`-relative operand at `bytes[at..at + 4]` of
    /// `site` names, for an instruction ending at `end` bytes in.
    fn target(site: &Site, at: usize, end: usize) -> usize {
        let d = i32::from_le_bytes(site.bytes[at..at + 4].try_into().unwrap());
        (site.at as i64 + end as i64 + i64::from(d)) as usize
    }

    #[test]
    fn values() {
        assert_eq!(parse_lod_scale("0"), None);
        assert_eq!(parse_lod_scale("stock"), None);
        assert_eq!(parse_lod_scale("low"), Some(0.25));
        assert_eq!(parse_lod_scale("0.35"), Some(0.35));
        assert_eq!(parse_lod_scale("2"), None);
        assert_eq!(parse_small_cull("high"), Some(3.0));
        assert_eq!(parse_small_cull("3.5"), Some(3.5));
        assert_eq!(parse_vehicle_lod_bias("0"), None);
        assert_eq!(parse_vehicle_lod_bias("1.5"), Some(1.5));
    }

    /// The expected bytes name the globals and the setter, and each
    /// replacement stores into the same global and is no longer than them.
    #[test]
    fn sites_and_replacements() {
        assert_eq!(target(&LOD_SCALE, 12, 16), LOD_SCALE_GLOBAL);
        assert_eq!(target(&SMALL_CULL, 12, 16), SMALL_CULL_GLOBAL);
        assert_eq!(target(&VEHICLE_LOD_BIAS, 9, 13), VEHICLE_LOD_BIAS_SETTER);

        let lod = lod_scale_code(0.25);
        assert_eq!(lod.len(), LOD_SCALE.bytes.len());
        assert_eq!(f32::from_bits(u32::from_le_bytes(lod[1..5].try_into().unwrap())), 0.25);
        let d = i32::from_le_bytes(lod[7..11].try_into().unwrap());
        assert_eq!((LOD_SCALE.at + 11) as i64 + i64::from(d), LOD_SCALE_GLOBAL as i64);

        let cull = small_cull_code(3.5);
        assert_eq!(cull.len(), SMALL_CULL.bytes.len());
        let d = i32::from_le_bytes(cull[2..6].try_into().unwrap());
        assert_eq!((SMALL_CULL.at + 10) as i64 + i64::from(d), SMALL_CULL_GLOBAL as i64);

        let bias = vehicle_lod_bias_code(1.5);
        assert_eq!(bias.len(), VEHICLE_LOD_BIAS.bytes.len());
        let d = i32::from_le_bytes(bias[2..6].try_into().unwrap());
        assert_eq!((VEHICLE_LOD_BIAS.at + 10) as i64 + i64::from(d), VEHICLE_LOD_BIAS_GLOBAL as i64);
    }
}
