use rustforge_core::{error, Result};

pub const MAX_MAP_BYTES: usize = 96 * 1024 * 1024;
const MAX_WORLD_BYTES: usize = 192 * 1024 * 1024;
const PIXELS: usize = 768;

pub struct Preview {
    pub size: u32,
    pub png: Vec<u8>,
}

pub fn render(map: &[u8]) -> Result<Preview> {
    let data = unpack(map)?;
    let mut size = 0;
    let mut height = None;
    let mut fallback = None;
    let mut paths = Vec::new();
    let mut world = data.as_slice();
    while !world.is_empty() {
        match field(&mut world)? {
            (1, Field::Int(n)) => size = u32::try_from(n).map_err(error)?,
            (2, Field::Bytes(mut layer)) => {
                let mut name = &[][..];
                let mut bytes = None;
                while !layer.is_empty() {
                    match field(&mut layer)? {
                        (1, Field::Bytes(value)) => name = value,
                        (2, Field::Bytes(value)) => bytes = Some(value),
                        _ => {}
                    }
                }
                if name == b"height" {
                    height = bytes;
                }
                if name == b"terrain" {
                    fallback = bytes;
                }
            }
            (4, Field::Bytes(path)) if paths.len() < 512 => {
                if let Some(path) = route(path)? {
                    paths.push(path);
                }
            }
            _ => {}
        }
    }
    if !(250..=16_000).contains(&size) {
        return Err("The map has no supported world size.".into());
    }
    let terrain = height
        .or(fallback)
        .ok_or("The map contains no terrain heights.")?;
    let side = (terrain.len() / 2).isqrt();
    if side < 2 || side * side * 2 != terrain.len() {
        return Err("The map height layer has an invalid resolution.".into());
    }
    let mut rgb = shade(terrain, side);
    for (color, points) in paths {
        for segment in points.windows(2) {
            let raster = |[x, z]: [f32; 2]| {
                [
                    ((x / size as f32 + 0.5) * PIXELS as f32) as i32,
                    ((0.5 - z / size as f32) * PIXELS as f32) as i32,
                ]
            };
            line(&mut rgb, raster(segment[0]), raster(segment[1]), color);
        }
    }
    let mut png = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut png, PIXELS as u32, PIXELS as u32);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        encoder
            .write_header()
            .map_err(error)?
            .write_image_data(&rgb)
            .map_err(error)?;
    }
    Ok(Preview { size, png })
}

fn unpack(map: &[u8]) -> Result<Vec<u8>> {
    if map.len() > MAX_MAP_BYTES {
        return Err("The map file exceeds the rendering limit.".into());
    }
    let mut source = map.get(12..).ok_or("The Rust map header is truncated.")?;
    let mut world = Vec::new();
    while !source.is_empty() {
        let flags = varint(&mut source)?;
        let raw = usize::try_from(varint(&mut source)?).map_err(error)?;
        if flags > 3 || raw == 0 || raw > 16 * 1024 * 1024 || world.len() + raw > MAX_WORLD_BYTES {
            return Err("The Rust map includes an unsupported compression block.".into());
        }
        if flags & 1 == 0 {
            world.extend_from_slice(take(&mut source, raw)?);
        } else {
            let stored = usize::try_from(varint(&mut source)?).map_err(error)?;
            let data = take(&mut source, stored)?;
            let offset = world.len();
            world.resize(offset + raw, 0);
            if lz4_flex::block::decompress_into(data, &mut world[offset..]).map_err(error)? != raw {
                return Err("The Rust map has an incomplete compression block.".into());
            }
        }
    }
    Ok(world)
}

fn take<'a>(source: &mut &'a [u8], n: usize) -> Result<&'a [u8]> {
    let (prefix, rest) = source
        .split_at_checked(n)
        .ok_or("The Rust map is truncated.")?;
    *source = rest;
    Ok(prefix)
}

fn varint(source: &mut &[u8]) -> Result<u64> {
    let mut result = 0;
    for shift in (0..=63).step_by(7) {
        let b = take(source, 1)?[0];
        if shift == 63 && b > 1 {
            break;
        }
        result |= u64::from(b & 127) << shift;
        if b < 128 {
            return Ok(result);
        }
    }
    Err("Invalid Rust map integer.".into())
}

enum Field<'a> {
    Int(u64),
    Bytes(&'a [u8]),
    Float(f32),
    Ignored,
}

fn field<'a>(source: &mut &'a [u8]) -> Result<(u64, Field<'a>)> {
    let key = varint(source)?;
    let value = match key & 7 {
        0 => Field::Int(varint(source)?),
        1 => {
            take(source, 8)?;
            Field::Ignored
        }
        2 => {
            let size = usize::try_from(varint(source)?).map_err(error)?;
            Field::Bytes(take(source, size)?)
        }
        5 => Field::Float(f32::from_le_bytes(
            take(source, 4)?.try_into().map_err(error)?,
        )),
        _ => return Err("Unknown Rust map field type.".into()),
    };
    Ok((key >> 3, value))
}

type Route = ([u8; 3], Vec<[f32; 2]>);

fn route(mut raw: &[u8]) -> Result<Option<Route>> {
    let mut name = "";
    let mut points = Vec::new();
    while !raw.is_empty() {
        match field(&mut raw)? {
            (1, Field::Bytes(bytes)) => name = std::str::from_utf8(bytes).unwrap_or(""),
            (15, Field::Bytes(mut vector)) if points.len() < 4096 => {
                let (mut x, mut z) = (0.0, 0.0);
                while !vector.is_empty() {
                    match field(&mut vector)? {
                        (1, Field::Float(n)) => x = n,
                        (3, Field::Float(n)) => z = n,
                        _ => {}
                    }
                }
                if x.is_finite() && z.is_finite() {
                    points.push([x, z]);
                }
            }
            _ => {}
        }
    }
    let name = name.to_ascii_lowercase();
    let color = if name.starts_with("road") {
        [193, 164, 115]
    } else if name.starts_with("river") {
        [46, 102, 129]
    } else if name.starts_with("rail") {
        [119, 106, 94]
    } else {
        return Ok(None);
    };
    Ok(Some((color, points)))
}

fn shade(terrain: &[u8], side: usize) -> Vec<u8> {
    let value = |x: usize, z: usize| {
        let at = (z.min(side - 1) * side + x.min(side - 1)) * 2;
        f32::from(i16::from_le_bytes([terrain[at], terrain[at + 1]])) / 32767.0 * 1000.0 - 500.0
    };
    let mut rgb = Vec::with_capacity(PIXELS * PIXELS * 3);
    for row in 0..PIXELS {
        let z = (PIXELS - 1 - row) * (side - 1) / (PIXELS - 1);
        for col in 0..PIXELS {
            let x = col * (side - 1) / (PIXELS - 1);
            let altitude = value(x, z);
            let light = ((value(x.saturating_sub(1), z + 1) - value(x + 1, z.saturating_sub(1)))
                * 2.4)
                .clamp(-34.0, 30.0);
            let color = if altitude < 0.0 {
                blend(
                    [54, 114, 129],
                    [16, 40, 56],
                    (-altitude / 57.0).clamp(0.0, 1.0),
                    light * 0.14,
                )
            } else if altitude < 6.5 {
                blend([158, 151, 107], [122, 139, 88], altitude / 6.5, light)
            } else if altitude < 103.0 {
                blend(
                    [96, 126, 75],
                    [149, 149, 109],
                    (altitude / 103.0).clamp(0.0, 1.0),
                    light,
                )
            } else {
                blend(
                    [149, 149, 109],
                    [224, 226, 220],
                    ((altitude - 103.0) / 115.0).clamp(0.0, 1.0),
                    light,
                )
            };
            rgb.extend(color);
        }
    }
    rgb
}

fn blend(a: [u8; 3], b: [u8; 3], amount: f32, light: f32) -> [u8; 3] {
    std::array::from_fn(|ch| {
        (f32::from(a[ch]) * (1.0 - amount) + f32::from(b[ch]) * amount + light).clamp(0.0, 255.0)
            as u8
    })
}

fn line(rgb: &mut [u8], [x, y]: [i32; 2], [to_x, to_y]: [i32; 2], color: [u8; 3]) {
    let bound = PIXELS as i32;
    if [x, y, to_x, to_y]
        .iter()
        .any(|n| !(-bound..bound * 2).contains(n))
    {
        return;
    }
    let (dx, dy) = (to_x - x, to_y - y);
    let steps = dx.abs().max(dy.abs()).max(1);
    for step in 0..=steps {
        let (x, y) = (x + dx * step / steps, y + dy * step / steps);
        if (0..bound).contains(&x) && (0..bound).contains(&y) {
            let at = (y as usize * PIXELS + x as usize) * 3;
            for (index, channel) in color.iter().enumerate() {
                rgb[at + index] =
                    ((u16::from(rgb[at + index]) + 2 * u16::from(*channel)) / 3) as u8;
            }
        }
    }
}
