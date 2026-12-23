use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    let ico_path = PathBuf::from("../WindowSwitcher/app.ico");
    println!("cargo:rerun-if-changed=../WindowSwitcher/app.ico");

    if env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") {
        return;
    }
    let Ok(ico) = fs::read(&ico_path) else {
        return;
    };
    if ico.len() < 6 {
        return;
    }
    let count = u16::from_le_bytes([ico[4], ico[5]]) as usize;
    if count == 0 || ico.len() < 6 + count * 16 {
        return;
    }

    let mut res = Vec::<u8>::new();
    // Standard 32-byte empty RES header
    res.extend_from_slice(&[
        0, 0, 0, 0, 32, 0, 0, 0, 0xFF, 0xFF, 0, 0, 0xFF, 0xFF, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0,
    ]);

    let mut group_data = Vec::<u8>::with_capacity(6 + count * 14);
    group_data.extend_from_slice(&ico[0..6]);

    for i in 0..count {
        let entry = &ico[6 + i * 16..6 + (i + 1) * 16];
        let img_size = u32::from_le_bytes([entry[8], entry[9], entry[10], entry[11]]) as usize;
        let img_off = u32::from_le_bytes([entry[12], entry[13], entry[14], entry[15]]) as usize;
        if img_off + img_size > ico.len() {
            return;
        }
        let icon_id = (i + 1) as u16;
        group_data.extend_from_slice(&entry[0..12]);
        group_data.extend_from_slice(&icon_id.to_le_bytes());

        append_res_entry(&mut res, 3, icon_id, &ico[img_off..img_off + img_size]);
    }

    append_res_entry(&mut res, 14, 1, &group_data);

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let res_path = out_dir.join("app.res");
    if fs::write(&res_path, &res).is_ok() {
        println!("cargo:rustc-link-arg-bins={}", res_path.display());
    }
}

fn append_res_entry(buf: &mut Vec<u8>, res_type: u16, res_id: u16, data: &[u8]) {
    buf.extend_from_slice(&(data.len() as u32).to_le_bytes());
    buf.extend_from_slice(&32u32.to_le_bytes());
    buf.extend_from_slice(&0xFFFFu16.to_le_bytes());
    buf.extend_from_slice(&res_type.to_le_bytes());
    buf.extend_from_slice(&0xFFFFu16.to_le_bytes());
    buf.extend_from_slice(&res_id.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes()); // DataVersion
    buf.extend_from_slice(&0x1030u16.to_le_bytes()); // MemoryFlags
    buf.extend_from_slice(&0x0409u16.to_le_bytes()); // en-US
    buf.extend_from_slice(&0u32.to_le_bytes()); // Version
    buf.extend_from_slice(&0u32.to_le_bytes()); // Characteristics
    buf.extend_from_slice(data);
    while buf.len() % 4 != 0 {
        buf.push(0);
    }
}