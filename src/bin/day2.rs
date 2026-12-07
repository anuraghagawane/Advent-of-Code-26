use std::{
    collections::HashMap,
    error::Error,
    fs::{self},
};

fn main() -> Result<(), Box<dyn Error>> {
    let seq = "rvbgyo";
    let file_content: String = fs::read_to_string("./inputs/day2.txt")?
        .chars()
        .filter(|ch| !ch.is_ascii_whitespace())
        .collect();
    let mut real_content: String = String::from("r");
    real_content.push_str(&file_content);

    let mut freq: HashMap<char, u32> = HashMap::new();
    for ch in real_content.chars() {
        *freq.entry(ch).or_insert(0) += 1;
    }
    println!("{:?}", real_content);

    let mut content_str = String::new();

    let mut ans = 0;
    for ch in seq.chars() {
        if let Some(val) = freq.get(&ch) {
            content_str.push_str(&ch.to_string().repeat(*val as usize));
        }
    }

    println!("{content_str}");

    let content = content_str.as_bytes();

    let mut map: HashMap<u8, i32> = HashMap::new();
    map.insert('r' as u8, 0);
    map.insert('o' as u8, 1);
    map.insert('y' as u8, 2);
    map.insert('g' as u8, 3);
    map.insert('b' as u8, 4);
    map.insert('v' as u8, 5);

    let default_val: i32 = -1;
    for w in content.windows(2) {
        let prev_val = map.get(&w[0]).unwrap_or(&default_val);
        let curr_val = map.get(&w[1]).unwrap_or(&default_val);

        let mut diff = curr_val - prev_val;
        if diff <= 0 {
            diff += 6;
        }
        ans += diff;
    }

    println!("{ans}");
    Ok(())
}
