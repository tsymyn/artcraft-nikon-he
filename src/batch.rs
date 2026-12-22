use super::{Result, convert, inspect, read_nef};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    time::Instant,
};

pub fn prompt(message: &str) -> Result<String> {
    print!("{message} ");
    io::stdout().flush()?;
    let mut line = String::new();
    io::stdin().read_line(&mut line)?;
    Ok(line.trim().trim_matches('"').to_owned())
}

fn linked(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        // Skip junctions and other reparse points as well as symlinks.
        meta.file_attributes() & 0x400 != 0
    }
    #[cfg(not(windows))]
    meta.is_symlink()
}

fn collect(root: &Path) -> Result<Vec<PathBuf>> {
    let mut dirs = vec![root.to_owned()];
    let mut files = vec![];
    while let Some(dir) = dirs.pop() {
        for item in fs::read_dir(dir)? {
            let entry = item?;
            let path = entry.path();
            let meta = fs::symlink_metadata(&path)?;
            if linked(&meta) {
                continue;
            }
            if meta.is_dir() {
                dirs.push(path)
            } else if meta.is_file()
                && path
                    .extension()
                    .is_some_and(|v| v.eq_ignore_ascii_case("nef"))
            {
                files.push(path);
            }
        }
    }
    files.sort();
    Ok(files)
}

// Resolve the nearest existing ancestor before creating any output directory.
fn output_dir(root: &Path, path: &Path) -> Result<PathBuf> {
    let absolute = std::path::absolute(path)?;
    if absolute
        .components()
        .any(|c| c == std::path::Component::ParentDir)
    {
        return Err("Use a full destination path without '..'".into());
    }
    let mut existing = absolute.as_path();
    while !existing.try_exists()? {
        existing = existing.parent().ok_or("Missing output drive")?
    }
    if existing.canonicalize()?.starts_with(root) {
        return Err("Choose a destination outside the source folder".into());
    }
    fs::create_dir_all(&absolute)?;
    let dest = absolute.canonicalize()?;
    if dest.starts_with(root) || root.starts_with(&dest) {
        return Err("Choose a separate output tree".into());
    }
    Ok(dest)
}

fn process(source: &Path, relative: &Path, dest: &Path) -> Result<&'static str> {
    let mut folder = dest.to_owned();
    for part in relative.parent().ok_or("No relative path")?.iter() {
        folder.push(part);
        if !folder.try_exists()? {
            fs::create_dir(&folder)?;
        }
        if linked(&fs::symlink_metadata(&folder)?) {
            return Err("Linked destination directory".into());
        }
    }
    let output = dest.join(relative).with_extension("dng");
    if output.try_exists()? {
        return Ok("existing");
    }
    let start = Instant::now();
    let data = read_nef(source)?;
    let strip = inspect(&data, false)?;
    convert(data, &strip, &output, start)?;
    Ok("converted")
}

pub fn interactive() -> Result<()> {
    println!(
        "Nikon HE / HE*  |  Offline DNG converter\nUse trusted originals only. Subfolders are included. Linked entries are skipped."
    );
    let input = prompt("Paste or drag a source folder here, then press Enter:")?;
    if input.is_empty() {
        return Ok(());
    }
    let root = Path::new(&input).canonicalize()?;
    let files = collect(&root)?;
    let mut selected = vec![];
    let mut counts = [0usize; 2];
    let mut other = vec![];
    for (i, path) in files.iter().enumerate() {
        if i % 20 == 0 {
            println!("Scanning {} of {}", i + 1, files.len());
        }
        let relative = path.strip_prefix(&root)?;
        match read_nef(path).and_then(|bytes| inspect(&bytes, false)) {
            Ok(s) => {
                counts[(s.mode - 13) as usize] += 1;
                selected.push((path, relative, s.mode));
            }
            Err(e) => other.push(format!("Skipped | {} | {e}", relative.display())),
        }
    }
    println!(
        "{} NEFs | HE {} | HE* {} | other or unreadable {}",
        files.len(),
        counts[0],
        counts[1],
        other.len()
    );
    for line in other.iter().take(5) {
        println!("{line}");
    }
    if selected.is_empty() {
        return Ok(());
    }
    match prompt("Choose 1 for one file, A for all, or Enter to exit:")?
        .to_ascii_lowercase()
        .as_str()
    {
        "1" => selected.truncate(1),
        "a" => {}
        _ => return Ok(()),
    }
    let output = prompt("Paste a separate output folder (existing DNGs will be skipped):")?;
    if output.is_empty() {
        return Ok(());
    }
    let dest = output_dir(&root, Path::new(&output))?;
    let (mut log, report) = tempfile::Builder::new()
        .prefix("HE-report-")
        .suffix(".txt")
        .tempfile_in(&dest)?
        .keep()?;
    println!("Local report: {}", report.display());
    writeln!(
        log,
        "HE {} | HE* {} | other or unreadable {}",
        counts[0],
        counts[1],
        other.len()
    )?;
    for line in other {
        writeln!(log, "{line}")?;
    }
    let mut totals = [0; 3];
    for (i, (path, relative, mode)) in selected.iter().enumerate() {
        println!("[{}/{}] {}", i + 1, selected.len(), relative.display());
        let timer = Instant::now();
        let status = match process(path, relative, &dest) {
            Ok(msg) => {
                totals[usize::from(msg == "existing")] += 1;
                msg.to_owned()
            }
            Err(e) => {
                totals[2] += 1;
                eprintln!("Failed: {e}");
                format!("failed: {e}")
            }
        };
        writeln!(
            log,
            "{status} | mode {mode} | {} ms | {}",
            timer.elapsed().as_millis(),
            relative.display()
        )?;
    }
    let summary = format!(
        "Converted {} | existing {} | failed {}",
        totals[0], totals[1], totals[2]
    );
    println!("{summary}");
    writeln!(log, "{summary}")?;
    if totals[2] > 0 {
        return Err("See the local report for failed files.".into());
    }
    Ok(())
}
