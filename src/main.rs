//! Offline bridge for trusted Nikon files. Never change the file on disk.
mod batch;
use craft_raw::{RawData, RawImage};
use craft_tiff::{ByteOrder, Ifd, Tiff, makernote};
use std::{
    env, fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    process::Command,
    time::Instant,
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

struct Strip {
    model: String,
    mode: u64,
    width: usize,
    height: usize,
    compression: usize,
    offset: usize,
    count: usize,
    order: ByteOrder,
}
fn field(ifd: &Ifd, tag: u16, size: usize) -> Result<usize> {
    let e = ifd.get(tag).ok_or("missing strip field")?;
    if e.count() != 1 || e.field_type().size() != size {
        return Err("expected one strip".into());
    }
    Ok(e.offset.try_into()?)
}

fn inspect(bytes: &[u8], verbose: bool) -> Result<Strip> {
    let t = Tiff::parse(bytes)?;
    let root = t.ifds.first().ok_or("no root")?;
    let make = root.string(271).unwrap_or_default();
    let model = root.string(272).unwrap_or_default();
    if !make.starts_with("NIKON") || t.bigtiff {
        return Err("expected Nikon NEF".into());
    }
    let raw = root
        .sub_ifds
        .iter()
        .find(|i| i.u32(259) == Some(34713))
        .ok_or("no Nikon compressed SubIFD")?;
    let note = t
        .exif()
        .and_then(|i| i.get(37500))
        .ok_or("missing maker note")?;
    let m = makernote::parse_makernote(bytes, note.offset, note.count() as u64, t.order, &make)
        .ok_or("invalid maker note")?;
    let mode = m
        .ifd
        .u64(0x93)
        .or_else(|| m.order.read_u16(m.ifd.bytes(0x51)?, 10).map(u64::from))
        .ok_or("unknown compression mode")?;
    let width = raw.u32(256).ok_or("no width")? as usize;
    let height = raw.u32(257).ok_or("no height")? as usize;
    let offset = raw.u32(273).ok_or("no offset")? as usize;
    let count = raw.u32(279).ok_or("no byte count")? as usize;
    let data = bytes
        .get(offset..offset.checked_add(count).ok_or("strip overflow")?)
        .ok_or("truncated NEF strip")?;
    if verbose {
        println!(
            "{model} mode={mode} {width}x{height} bits={:?} ISO={:?} orientation={:?}",
            raw.u32(258),
            t.exif().and_then(|e| e.u32(34855)),
            root.u32(274)
        );
    }
    if !matches!(mode, 13 | 14) || !data.starts_with(&[255, 16, 255, 80]) {
        return Err("not a recognized HE/HE* stream".into());
    }
    if !matches!(
        model.trim(),
        "NIKON Z 8" | "NIKON Z 9" | "NIKON Z f" | "NIKON Z 6_3" | "NIKON Z 6III"
    ) || raw.u32(258) != Some(14)
        || raw.u32(277) != Some(1)
        || width == 0
        || height == 0
        || width > 10000
        || height > 8000
        || count < 64
    {
        return Err("unsupported body or sensor layout".into());
    }
    Ok(Strip {
        model,
        mode,
        width,
        height,
        compression: field(raw, 259, 2)?,
        offset: field(raw, 273, 4)?,
        count: field(raw, 279, 4)?,
        order: t.order,
    })
}

fn tool(name: &str) -> PathBuf {
    if let Ok(exe) = env::current_exe() {
        let sibling = exe.with_file_name(format!("{name}{}", env::consts::EXE_SUFFIX));
        if sibling.is_file() {
            return sibling;
        }
    }
    let dir = env::var_os("LIBRAW_BIN")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(".research/LibRaw/bin"));
    env::current_dir()
        .unwrap_or_default()
        .join(dir)
        .join(format!("{name}{}", env::consts::EXE_SUFFIX))
}

fn unpack(mut bytes: Vec<u8>, s: &Strip) -> Result<RawImage> {
    let dir = tempfile::tempdir()?;
    let input = dir.path().join("input.NEF");
    fs::write(&input, &bytes)?;
    let now = Instant::now();
    let status = Command::new(tool("unprocessed_raw"))
        .arg("-q")
        .current_dir(dir.path())
        .arg("input.NEF")
        .status()?;
    if !status.success() {
        return Err("LibRaw failed".into());
    }
    println!("unpack_ms={}", now.elapsed().as_millis());
    let pgm = fs::File::open(dir.path().join("input.NEF.pgm"))?;
    let header = format!("P5\n{} {}\n65535\n", s.width, s.height);
    let len = s.width * s.height * 2;
    if pgm.metadata()?.len() != (header.len() + len) as u64 {
        return Err("wrong sensor size".into());
    }
    let mut plane = Vec::new();
    pgm.take((header.len() + len + 1) as u64)
        .read_to_end(&mut plane)?;
    let pixels = plane
        .strip_prefix(header.as_bytes())
        .filter(|p| p.len() == len)
        .ok_or("bad sensor header")?;
    // Only the in-memory TIFF directory changes. Keep 14 significant bits
    // and give craft-raw an uncompressed Word16 strip in the TIFF byte order.
    let mut fields = vec![];
    s.order.put_u16(&mut fields, 1);
    s.order.put_u32(&mut fields, bytes.len().try_into()?);
    s.order.put_u32(&mut fields, len.try_into()?);
    bytes[s.compression..s.compression + 2].copy_from_slice(&fields[..2]);
    bytes[s.offset..s.offset + 4].copy_from_slice(&fields[2..6]);
    bytes[s.count..s.count + 4].copy_from_slice(&fields[6..]);
    bytes.reserve(len);
    for p in pixels.as_chunks::<2>().0 {
        s.order.put_u16(&mut bytes, u16::from_be_bytes(*p))
    }
    let mut raw = craft_raw::decode(&bytes)?;
    drop(bytes);
    let RawData::U16(ref v) = raw.data else {
        return Err("expected integer mosaic".into());
    };
    if raw.cpp != 1
        || raw.bits != 14
        || (raw.width, raw.height) != (s.width, s.height)
        || v.len() != len / 2
        || v.iter()
            .zip(pixels.as_chunks::<2>().0)
            .any(|(&x, p)| x != u16::from_be_bytes(*p))
    {
        return Err("sensor transfer mismatch".into());
    }
    let info = Command::new(tool("raw-identify"))
        .arg("-v")
        .current_dir(dir.path())
        .arg("input.NEF")
        .output()?;
    if !info.status.success() {
        return Err("metadata lookup failed".into());
    }
    let text = String::from_utf8_lossy(&info.stdout);
    raw.color.color_matrix[0] = Some(camera_matrix(&text)?);
    raw.color.illuminant[0] = 21;
    if raw.wb_multipliers.is_none()
        || raw.cfa.is_none()
        || raw.notices.assumed_cfa
        || v.iter().any(|&x| x > 16383)
        || v.iter().all(|&x| x == 0)
    {
        return Err("invalid sensor range or missing white balance/CFA".into());
    }
    println!(
        "black={:?} white={:?} crop={:?} wb={:?} cfa={:?} range={:?}..{:?}",
        raw.black.values,
        raw.white,
        raw.crop,
        raw.wb_multipliers,
        raw.cfa,
        v.iter().min(),
        v.iter().max()
    );
    Ok(raw)
}

fn camera_matrix(text: &str) -> Result<[[f64; 3]; 3]> {
    let mut lines = text
        .lines()
        .skip_while(|l| l.trim() != "XYZ->CamRGB matrix:")
        .skip(1);
    let mut matrix = [[0.; 3]; 3];
    for row in &mut matrix {
        let values = lines
            .next()
            .ok_or("missing camera matrix")?
            .split_whitespace()
            .map(str::parse::<f64>)
            .collect::<std::result::Result<Vec<_>, _>>()?;
        if values.len() != 3 || !values.iter().all(|x| x.is_finite()) {
            return Err("invalid matrix".into());
        }
        row.copy_from_slice(&values);
    }
    if matrix.iter().any(|r| r.iter().all(|&v| v == 0.0)) {
        return Err("empty color matrix".into());
    }
    Ok(matrix)
}

fn read_nef(path: &Path) -> Result<Vec<u8>> {
    let file = fs::File::open(path)?;
    const MAX: u64 = 128 * 1024 * 1024;
    if !file.metadata()?.is_file() || file.metadata()?.len() > MAX {
        return Err("expected file <=128 MiB".into());
    }
    let mut bytes = vec![];
    file.take(MAX + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX {
        return Err("input too large".into());
    }
    Ok(bytes)
}
fn run() -> Result<()> {
    let start = Instant::now();
    let args: Vec<_> = env::args_os().skip(1).collect();
    if args.is_empty() {
        return batch::interactive();
    }
    if args.len() != 2 {
        return Err(
            "usage: he-bridge INPUT.NEF OUTPUT.dng | --inspect INPUT.NEF | --control INPUT.NEF"
                .into(),
        );
    }
    let check = args[0] == "--inspect" || args[0] == "--control";
    let path = Path::new(&args[usize::from(check)]);
    let bytes = read_nef(path)?;
    if args[0] == "--control" {
        let raw = craft_raw::decode(&bytes)?;
        println!(
            "native {:?} {}x{} bits={} ms={}",
            raw.format,
            raw.width,
            raw.height,
            raw.bits,
            start.elapsed().as_millis()
        );
        return Ok(());
    }
    let s = inspect(&bytes, true)?;
    println!("{} {}", s.model, if s.mode == 13 { "HE" } else { "HE*" });
    if check {
        return Ok(());
    }
    let out = Path::new(&args[1]);
    convert(bytes, &s, out, start)
}
fn convert(bytes: Vec<u8>, s: &Strip, out: &Path, start: Instant) -> Result<()> {
    if out
        .extension()
        .is_none_or(|x| !x.eq_ignore_ascii_case("dng"))
        || out.try_exists()?
    {
        return Err("choose a new .dng output path".into());
    }
    let raw = unpack(bytes, s)?;
    let dng = craft_raw::write_dng(&raw, &Default::default())?;
    let decoded = craft_raw::decode(&dng)?;
    let (RawData::U16(a), RawData::U16(b)) = (&raw.data, &decoded.data) else {
        return Err("not integer RAW".into());
    };
    let neutral = decoded.color.as_shot_neutral.ok_or("missing DNG neutral")?;
    let gains = raw.wb_multipliers.ok_or("missing WB")?;
    if neutral
        .iter()
        .zip(gains)
        .any(|(&n, g)| (n - 1.0 / f64::from(g)).abs() > 1e-5)
        || raw.color.color_matrix != decoded.color.color_matrix
        || decoded.color.illuminant[0] != 21
        || a != b
        || raw.width != decoded.width
        || raw.height != decoded.height
        || raw.cfa != decoded.cfa
        || raw.orientation != decoded.orientation
        || raw.crop != decoded.crop
        || raw.active_area != decoded.active_area
        || raw.white != decoded.white
        || raw.black.values != decoded.black.values
    {
        return Err(format!(
            "DNG mismatch: {:?} {:?} {:?} {:?} {:?}",
            decoded.cfa,
            decoded.crop,
            decoded.black.values,
            decoded.white,
            a == b
        )
        .into());
    }
    let mut tmp = tempfile::NamedTempFile::new_in(
        out.parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new(".")),
    )?;
    tmp.write_all(&dng)?;
    tmp.persist_noclobber(out)?;
    println!(
        "{} samples max_error=0 mae=0 bytes={} total_ms={}",
        a.len(),
        dng.len(),
        start.elapsed().as_millis()
    );
    Ok(())
}
fn main() {
    let result = run();
    if let Err(e) = &result {
        eprintln!("{e}");
    }
    if env::args_os().len() == 1 {
        let _ = batch::prompt("Press Enter to close.");
    }
    if result.is_err() {
        std::process::exit(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reject_incomplete_inputs() {
        for bytes in [
            &b""[..],
            b"II*\x00",
            b"MM\0*\0\0\0\x08\0\0\0\0\0\0",
            b"\xff\xd8\xff\xd9",
        ] {
            assert!(inspect(bytes, false).is_err());
        }
    }

    #[test]
    fn matrix_has_three_finite_rows() {
        let text = "XYZ->CamRGB matrix:\n1 0 0\n0 1 0\n0 0 1\n";
        assert_eq!(camera_matrix(text).unwrap()[1], [0., 1., 0.]);
        for bad in ["", "1 2", "NaN 1 2", "0 0 0", "1 2 3 4"] {
            assert!(camera_matrix(&text.replace("0 1 0", bad)).is_err());
        }
        assert!(camera_matrix("missing").is_err());
    }
}
