//! `cargo xtask icons [<folder>]`: renders StatLab's icons and share image from one drawing of the
//! mark, into public/ unless a folder is given. Chromium draws them (as for the end-to-end tests,
//! through the DevTools protocol). The PNG, ICO and JPEG files it writes are committed, so the build
//! does not run it. A translation of v1's `scripts/icons/render.mjs`, which drove Playwright.

use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use serde_json::json;

use crate::build::base64;
use crate::e2e::cdp::{Browser, Cdp};
use crate::{Result, root};

const BLUE: &str = "#1f4fbf";
const GOLD: &str = "#ffc94d";

/// The mark on a 32-unit grid: a flask holding a bell-shaped histogram (as public/favicon.svg).
fn mark() -> String {
    format!(
        r##"
  <rect x="9.05" y="22.6" width="2.3" height="2.8" rx="0.4" fill="{GOLD}"/>
  <rect x="11.95" y="19.4" width="2.3" height="6" rx="0.4" fill="{GOLD}"/>
  <rect x="14.85" y="15.6" width="2.3" height="9.8" rx="0.4" fill="{GOLD}"/>
  <rect x="17.75" y="19.4" width="2.3" height="6" rx="0.4" fill="{GOLD}"/>
  <rect x="20.65" y="22.6" width="2.3" height="2.8" rx="0.4" fill="{GOLD}"/>
  <path d="M13.5 5.5V12L6 26H26L18.5 12V5.5" fill="none" stroke="#fff" stroke-width="2.2" stroke-linejoin="round"/>
  <path d="M11 5.5H21" stroke="#fff" stroke-width="2.2" stroke-linecap="round"/>"##
    )
}

/// The mark scaled about the centre of the 32-unit square.
fn scaled(scale: f64) -> String {
    format!(r#"<g transform="translate(16 16) scale({scale}) translate(-16 -16)">{}</g>"#, mark())
}

#[derive(Clone, Copy)]
enum Shape {
    /// Rounded tile, as the favicon.
    Rounded,
    /// Full-bleed square: iOS and Android cut their own corners. Scaled so the mark stays inside
    /// the maskable-icon safe zone (a circle of 40% of the size).
    Full,
    /// macOS-style tile: a rounded square on the icon grid (824 of 1024, centred) with a
    /// transparent margin.
    Mac,
}

fn svg(shape: Shape) -> String {
    let body = match shape {
        Shape::Rounded => format!(r#"<rect width="32" height="32" rx="7" fill="{BLUE}"/>{}"#, mark()),
        Shape::Full => format!(r#"<rect width="32" height="32" fill="{BLUE}"/>{}"#, scaled(0.8)),
        Shape::Mac => format!(
            r#"<g transform="translate(16 16) scale({}) translate(-16 -16)"><rect width="32" height="32" rx="7.2" fill="{BLUE}"/>{}</g>"#,
            824.0 / 1024.0,
            scaled(0.92)
        ),
    };
    format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32">{body}</svg>"#)
}

/// The share image shown when a link to statlab.cc is posted in a chat or social network.
fn share(sora: &str) -> String {
    let rounded = svg(Shape::Rounded);
    format!(
        r##"<!doctype html>
<html><head><style>
  @font-face {{ font-family: Sora; src: url(data:font/woff2;base64,{sora}) format('woff2'); font-weight: 100 800; }}
  * {{ box-sizing: border-box; }}
  html, body {{ margin: 0; width: 1200px; height: 630px; }}
  body {{
    position: relative; overflow: hidden; display: flex; flex-direction: column; justify-content: center;
    padding: 0 96px 64px; background: linear-gradient(135deg, #1a43a6 0%, {BLUE} 55%, #2a62dc 100%);
    color: #fff; font-family: system-ui, 'Segoe UI', Roboto, Arial, sans-serif;
  }}
  .brand {{ display: flex; align-items: center; gap: 28px; }}
  .brand svg {{ width: 132px; height: 132px; filter: drop-shadow(0 6px 18px rgb(0 0 0 / 0.25)); }}
  .name {{ font-family: Sora; font-size: 104px; font-weight: 700; letter-spacing: -2px; line-height: 1; }}
  .edition {{ margin-left: 18px; padding: 4px 14px 6px; border: 4px solid {GOLD}; border-radius: 14px; color: {GOLD}; font-size: 48px; font-weight: 700; vertical-align: 14px; }}
  .tagline {{ margin: 40px 0 0; font-size: 48px; font-weight: 600; line-height: 1.2; }}
  .detail {{ margin: 18px 0 0; color: rgb(255 255 255 / 0.85); font-size: 30px; line-height: 1.35; }}
  .chart {{ position: absolute; left: 0; bottom: 18px; opacity: 0.2; }}
</style></head><body>
  <svg class="chart" width="1200" height="84" viewBox="0 0 1200 84" fill="none" stroke="#fff" stroke-width="4" stroke-linecap="round" stroke-linejoin="round">
    <path d="M0 8H1200M0 76H1200" stroke-dasharray="14 12"/>
    <path d="M0 42H1200" stroke-width="2.5"/>
    <path d="M96 46L156 30L216 52L276 36L336 44L396 20L456 56L516 34L576 62L636 28L696 46L756 38L816 54L876 26L936 48L996 40L1056 58L1116 32L1176 44"/>
  </svg>
  <div class="brand">{rounded}<div class="name">StatLab<span class="edition">SPC</span></div></div>
  <p class="tagline">Free, open-source statistics<br>for engineers</p>
  <p class="detail">SPC, capability and measurement studies in your browser.<br>No install, no account. Your data never leaves your computer.</p>
</body></html>"##
    )
}

/// An .ico holding PNG images (supported by every browser since Windows Vista-era icons).
fn ico(pngs: &[(u32, Vec<u8>)]) -> Vec<u8> {
    let mut header = Vec::with_capacity(6 + 16 * pngs.len());
    let count = u16::try_from(pngs.len()).unwrap_or(u16::MAX);
    header.extend_from_slice(&0u16.to_le_bytes());
    header.extend_from_slice(&1u16.to_le_bytes());
    header.extend_from_slice(&count.to_le_bytes());
    let mut offset = 6 + 16 * pngs.len();
    for (size, data) in pngs {
        let side = if *size >= 256 { 0 } else { *size as u8 };
        header.extend_from_slice(&[side, side, 0, 0]);
        header.extend_from_slice(&1u16.to_le_bytes());
        header.extend_from_slice(&32u16.to_le_bytes());
        header.extend_from_slice(&(data.len() as u32).to_le_bytes());
        header.extend_from_slice(&(offset as u32).to_le_bytes());
        offset += data.len();
    }
    pngs.iter().fold(header, |mut out, (_, data)| {
        out.extend_from_slice(data);
        out
    })
}

fn unbase64(text: &str) -> Result<Vec<u8>> {
    let value = |c: u8| -> Result<u32> {
        Ok(match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return Err(format!("not base64: {:?}", c as char)),
        }
        .into())
    };
    let digits: Vec<u8> = text.bytes().filter(|c| *c != b'=').collect();
    let mut out = Vec::with_capacity(digits.len() * 3 / 4);
    for chunk in digits.chunks(4) {
        let n = chunk.iter().enumerate().try_fold(0u32, |n, (i, &c)| Ok::<_, String>(n | value(c)? << (18 - 6 * i)))?;
        for i in 0..chunk.len().saturating_sub(1) {
            out.push((n >> (16 - 8 * i)) as u8);
        }
    }
    Ok(out)
}

/// One page in the browser, drawn at a given size.
struct Painter {
    cdp: Cdp,
    session: String,
}

impl Painter {
    fn open(browser: &Browser) -> Result<Painter> {
        let mut cdp = Cdp::connect(&browser.address)?;
        let target =
            cdp.call(None, "Target.createTarget", json!({ "url": "about:blank" }))?["targetId"].as_str().unwrap_or_default().to_owned();
        let session = cdp.call(None, "Target.attachToTarget", json!({ "targetId": target, "flatten": true }))?["sessionId"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        Ok(Painter { cdp, session })
    }

    /// Draw a page at width × height (one pixel per CSS pixel), with a transparent background
    /// unless the page paints one, and take a picture of it.
    fn paint(&mut self, html: &str, width: u32, height: u32, format: serde_json::Value) -> Result<Vec<u8>> {
        let session = Some(self.session.as_str());
        self.cdp.call(
            session,
            "Emulation.setDeviceMetricsOverride",
            json!({ "width": width, "height": height, "deviceScaleFactor": 1, "mobile": false }),
        )?;
        self.cdp.call(session, "Emulation.setDefaultBackgroundColorOverride", json!({ "color": { "r": 0, "g": 0, "b": 0, "a": 0 } }))?;
        self.cdp.call(session, "Page.navigate", json!({ "url": format!("data:text/html;base64,{}", base64(html.as_bytes())) }))?;
        let start = Instant::now();
        loop {
            let ready = self.cdp.call(
                session,
                "Runtime.evaluate",
                json!({ "expression": "document.readyState === 'complete' && document.fonts.ready.then(() => true)", "awaitPromise": true, "returnByValue": true }),
            )?;
            if ready["result"]["value"] == true {
                break;
            }
            if start.elapsed() > Duration::from_secs(20) {
                return Err("The page did not load.".to_owned());
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let shot = self.cdp.call(session, "Page.captureScreenshot", format)?;
        unbase64(shot["data"].as_str().unwrap_or_default())
    }

    fn png(&mut self, shape: Shape, size: u32) -> Result<Vec<u8>> {
        let page = format!(
            "<style>html,body{{margin:0;background:transparent}}svg{{display:block;width:{size}px;height:{size}px}}</style>{}",
            svg(shape)
        );
        self.paint(&page, size, size, json!({ "format": "png" }))
    }
}

pub fn icons(args: &[String]) -> Result<()> {
    let folder = match args {
        [] => root().join("public"),
        [folder] => PathBuf::from(folder),
        _ => return Err("Usage: cargo xtask icons [<folder>]".to_owned()),
    };
    fs::create_dir_all(&folder).map_err(|error| format!("{}: {error}", folder.display()))?;
    let write = |name: &str, bytes: Vec<u8>| fs::write(folder.join(name), bytes).map_err(|error| format!("{name}: {error}"));
    let font = root().join("src/fonts/sora-latin-wght-normal.woff2");
    let sora = base64(&fs::read(&font).map_err(|error| format!("{}: {error}", font.display()))?);

    let browser = Browser::launch()?;
    let mut painter = Painter::open(&browser)?;
    write("apple-touch-icon.png", painter.png(Shape::Full, 180)?)?;
    write("icon-192.png", painter.png(Shape::Mac, 192)?)?;
    write("icon-512.png", painter.png(Shape::Mac, 512)?)?;
    write("icon-maskable-512.png", painter.png(Shape::Full, 512)?)?;
    let mut images = Vec::new();
    for size in [16, 32, 48, 256] {
        images.push((size, painter.png(Shape::Rounded, size)?));
    }
    write("favicon.ico", ico(&images))?;
    // JPEG keeps the gradient small: some chat apps skip previews of images over about 300 kB.
    write("og-image.jpg", painter.paint(&share(&sora), 1200, 630, json!({ "format": "jpeg", "quality": 88 }))?)?;
    println!("Wrote the icons and og-image.jpg to {}", folder.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{base64, ico, unbase64};

    #[test]
    fn reads_base64_back() {
        for data in [&b""[..], b"a", b"ab", b"abc", b"abcd", &[0, 255, 128, 7, 9]] {
            assert_eq!(unbase64(&base64(data)).unwrap(), data);
        }
    }

    #[test]
    fn writes_an_ico_directory() {
        let file = ico(&[(16, vec![1, 2, 3]), (256, vec![4])]);
        assert_eq!(&file[..6], &[0, 0, 1, 0, 2, 0]);
        // The first entry: 16 × 16, one plane, 32 bits, 3 bytes at offset 6 + 32.
        assert_eq!(&file[6..22], &[16, 16, 0, 0, 1, 0, 32, 0, 3, 0, 0, 0, 38, 0, 0, 0]);
        // 256 is written as 0.
        assert_eq!(&file[22..24], &[0, 0]);
        assert_eq!(&file[38..], &[1, 2, 3, 4]);
    }
}
