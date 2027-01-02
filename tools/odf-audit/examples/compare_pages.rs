// Compare Poppler renders one page at a time, without a perceptual threshold.
use std::{
    env,
    io::{self, Error},
    path::Path,
    process::{Command, ExitCode},
};

fn run(tool: &str, args: &[&str], path: &Path) -> io::Result<Vec<u8>> {
    let mut cmd = Command::new(tool);
    cmd.args(args).arg(path.canonicalize()?);
    if tool == "pdftotext" {
        cmd.arg("-");
    }
    let result = cmd.output()?;
    if !result.status.success() {
        return Err(Error::other(format!(
            "{tool}: {}",
            String::from_utf8_lossy(&result.stderr)
        )));
    }
    Ok(result.stdout)
}

fn pages(path: &Path) -> io::Result<usize> {
    let text = run("pdftotext", &["-layout"], path)?;
    let count = text.iter().filter(|&&b| b == 12).count();
    if count == 0 {
        return Err(Error::other("No page separators from pdftotext"));
    }
    Ok(count)
}

fn pixels(ppm: &[u8]) -> io::Result<(usize, usize, &[u8])> {
    // Poppler emits a three-line binary PPM header. Never trim pixel bytes.
    let mut lines = ppm.splitn(4, |&b| b == b'\n');
    let invalid = || Error::other("Invalid Poppler P6 output");
    if lines.next() != Some(&b"P6"[..]) {
        return Err(invalid());
    }
    let dims = std::str::from_utf8(lines.next().ok_or_else(invalid)?).map_err(|_| invalid())?;
    let dim = |s: &str| {
        s.parse::<usize>()
            .ok()
            .filter(|v| (1..=640).contains(v))
            .ok_or_else(invalid)
    };
    let (w, h) = dims.split_once(' ').ok_or_else(invalid)?;
    let (w, h) = (dim(w)?, dim(h)?);
    if lines.next() != Some(&b"255"[..]) {
        return Err(invalid());
    }
    let data = lines
        .next()
        .filter(|x| x.len() == w * h * 3)
        .ok_or_else(invalid)?;
    Ok((w, h, data))
}

fn compare(left: &[u8], right: &[u8]) -> io::Result<(usize, u64, Option<[usize; 4]>)> {
    let (w, h, a) = pixels(left)?;
    let (width, height, b) = pixels(right)?;
    if (w, h) != (width, height) {
        return Err(Error::other(format!(
            "Page size changed from {w}x{h} to {width}x{height}"
        )));
    }
    let mut bounds = [w, h, 0, 0];
    let mut count = 0;
    let mut error = 0;
    for (i, (p, q)) in a.chunks_exact(3).zip(b.chunks_exact(3)).enumerate() {
        if p != q {
            count += 1;
            error += p
                .iter()
                .zip(q)
                .map(|(&x, &y)| u64::from(x.abs_diff(y)))
                .sum::<u64>();
            let (x, y) = (i % w, i / w);
            bounds = [
                bounds[0].min(x),
                bounds[1].min(y),
                bounds[2].max(x + 1),
                bounds[3].max(y + 1),
            ];
        }
    }
    Ok((count, error, (count > 0).then_some(bounds)))
}

fn main() -> io::Result<ExitCode> {
    let files = env::args_os().skip(1).collect::<Vec<_>>();
    let [a, b] = files.as_slice() else {
        return Err(Error::other("Expected two PDF paths"));
    };
    let (a, b) = (Path::new(a), Path::new(b));
    let n = pages(a)?;
    if n != pages(b)? {
        return Err(Error::other("Page count changed"));
    }
    let mut status = ExitCode::SUCCESS;
    for page in 1..=n {
        let render = |path| {
            run(
                "pdftoppm",
                &["-scale-to", "640", "-singlefile", "-f", &page.to_string()],
                path,
            )
        };
        let (changed, error, bounds) = compare(&render(a)?, &render(b)?)?;
        println!("page={page} pixels={changed} rgb={error} bounds={bounds:?}");
        if changed > 0 {
            status = ExitCode::FAILURE
        }
    }
    Ok(status)
}

#[test]
fn preserves_binary_whitespace_and_reports_single_pixel() {
    let a = b"P6\n2 1\n255\n\n \tABC";
    assert_eq!(compare(a, a).unwrap(), (0, 0, None));
    assert_eq!(
        compare(a, b"P6\n2 1\n255\n\n \tAAD").unwrap(),
        (1, 2, Some([1, 0, 2, 1]))
    );
    assert!(pixels(&a[..a.len() - 1]).is_err());
}
