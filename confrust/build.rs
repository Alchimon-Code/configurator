use std::env;
use std::fs;
use std::path::PathBuf;

fn find_script_payload<'a>(html: &'a str, id: &str) -> Result<&'a str, String> {
    let needle = format!("id=\"{id}\"");
    let pos = html
        .find(&needle)
        .ok_or_else(|| format!("Не найден блок <script {needle}> в HTML"))?;
    let gt = html[pos..]
        .find('>')
        .ok_or_else(|| format!("Некорректный тег <script {needle}>"))?
        + pos
        + 1;
    let end = html[gt..]
        .find("</script>")
        .ok_or_else(|| format!("Не найден закрывающий </script> для {needle}"))?
        + gt;
    Ok(html[gt..end].trim())
}

fn b64_val(b: u8) -> Option<u8> {
    match b {
        b'A'..=b'Z' => Some(b - b'A'),
        b'a'..=b'z' => Some(b - b'a' + 26),
        b'0'..=b'9' => Some(b - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}

fn decode_base64(input: &str) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(input.len() * 3 / 4);
    let mut buf = [0u8; 4];
    let mut n = 0usize;
    let mut pad = 0usize;

    for &b in input.as_bytes() {
        if b.is_ascii_whitespace() {
            continue;
        }
        if b == b'=' {
            buf[n] = 0;
            n += 1;
            pad += 1;
        } else if let Some(v) = b64_val(b) {
            if pad > 0 {
                return Err("Некорректное выравнивание base64".into());
            }
            buf[n] = v;
            n += 1;
        } else {
            return Err(format!("Недопустимый байт base64: {b}"));
        }
        if n == 4 {
            let triple = ((buf[0] as u32) << 18)
                | ((buf[1] as u32) << 12)
                | ((buf[2] as u32) << 6)
                | (buf[3] as u32);
            out.push(((triple >> 16) & 0xFF) as u8);
            if pad < 2 {
                out.push(((triple >> 8) & 0xFF) as u8);
            }
            if pad < 1 {
                out.push((triple & 0xFF) as u8);
            }
            n = 0;
            pad = 0;
        }
    }
    if n != 0 {
        return Err("Неполный блок base64".into());
    }
    Ok(out)
}

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let src_html = manifest_dir.join("..").join("configurator").join("konfigurator.html");
    println!("cargo:rerun-if-changed={}", src_html.display());

    let html = fs::read_to_string(&src_html).unwrap_or_else(|e| {
        panic!("Не удалось прочитать {}: {e}", src_html.display());
    });

    let data_b64 = find_script_payload(&html, "data-gz").expect("data-gz");
    let specs_b64 = find_script_payload(&html, "specs-gz").expect("specs-gz");

    let data_gz = decode_base64(data_b64).expect("decode data-gz base64");
    let specs_gz = decode_base64(specs_b64).expect("decode specs-gz base64");

    assert!(
        data_gz.len() > 1000 && data_gz[0] == 0x1F && data_gz[1] == 0x8B,
        "data-gz не похож на gzip (len={})",
        data_gz.len()
    );
    assert!(
        specs_gz.len() > 1000 && specs_gz[0] == 0x1F && specs_gz[1] == 0x8B,
        "specs-gz не похож на gzip (len={})",
        specs_gz.len()
    );

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    fs::write(out_dir.join("data.json.gz"), &data_gz).expect("write data.json.gz");
    fs::write(out_dir.join("specs.json.gz"), &specs_gz).expect("write specs.json.gz");
}
