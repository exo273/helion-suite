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
            .filter(|v| (1..=4096).contains(v))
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

#[derive(Debug, Default, PartialEq)]
struct Difference {
    changed: usize,
    error: u64,
    bounds: Option<[usize; 4]>,
    one_level: usize,
    peak: u8,
}

fn compare(left: &[u8], right: &[u8]) -> io::Result<Difference> {
    let (w, h, a) = pixels(left)?;
    let (width, height, b) = pixels(right)?;
    if (w, h) != (width, height) {
        return Err(Error::other(format!(
            "Page size changed from {w}x{h} to {width}x{height}"
        )));
    }
    let mut bounds = [w, h, 0, 0];
    let mut diff = Difference::default();
    for (i, (p, q)) in a.chunks_exact(3).zip(b.chunks_exact(3)).enumerate() {
        if p != q {
            diff.changed += 1;
            let mut peak = 0;
            for (&left, &right) in p.iter().zip(q) {
                let delta = left.abs_diff(right);
                peak = peak.max(delta);
                diff.error += u64::from(delta);
            }
            diff.peak = diff.peak.max(peak);
            diff.one_level += usize::from(peak == 1);
            let (x, y) = (i % w, i / w);
            bounds = [
                bounds[0].min(x),
                bounds[1].min(y),
                bounds[2].max(x + 1),
                bounds[3].max(y + 1),
            ];
        }
    }
    diff.bounds = (diff.changed > 0).then_some(bounds);
    Ok(diff)
}

fn main() -> io::Result<ExitCode> {
    let files = env::args_os().skip(1).collect::<Vec<_>>();
    let (scale, a, b) = match files.as_slice() {
        [a, b] => (640, a, b),
        [flag, size, a, b] if flag == "--scale-to" => {
            let scale = size
                .to_str()
                .and_then(|s| s.parse::<u32>().ok())
                .filter(|x| (1..=4096).contains(x))
                .ok_or_else(|| Error::other("Scale must be between 1 and 4096 pixels"))?;
            (scale, a, b)
        }
        _ => {
            return Err(Error::other(
                "Expected [--scale-to pixels] original.pdf strict.pdf",
            ));
        }
    };
    let scale = scale.to_string();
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
                &["-scale-to", &scale, "-singlefile", "-f", &page.to_string()],
                path,
            )
        };
        let Difference {
            changed,
            error,
            bounds,
            one_level,
            peak,
        } = compare(&render(a)?, &render(b)?)?;
        println!(
            "page={page} pixels={changed} rgb={error} bounds={bounds:?} one_level={one_level} peak={peak}"
        );
        if changed > 0 {
            status = ExitCode::FAILURE
        }
    }
    Ok(status)
}

#[test]
fn preserves_binary_whitespace_and_reports_single_pixel() {
    let a = b"P6\n2 1\n255\n\n \tABC";
    assert_eq!(compare(a, a).unwrap(), Difference::default());
    assert_eq!(
        compare(a, b"P6\n2 1\n255\n\n \tAAD").unwrap(),
        Difference {
            changed: 1,
            error: 2,
            bounds: Some([1, 0, 2, 1]),
            one_level: 1,
            peak: 1
        }
    );
    assert!(pixels(&a[..a.len() - 1]).is_err());
}

#[test]
fn distinguishes_rounding_from_larger_deltas_without_excluding_either() {
    let diff = compare(b"P6\n2 1\n255\nabc\x00xy", b"P6\n2 1\n255\nbcd\xffxy").unwrap();
    assert_eq!(diff.changed, 2);
    assert_eq!(diff.one_level, 1);
    assert_eq!(diff.error, 258);
    assert_eq!(diff.peak, 255);
    assert_eq!(diff.bounds, Some([0, 0, 2, 1]));
}
