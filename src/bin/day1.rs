use std::{cmp::Reverse, collections::HashMap, error::Error, fs};

fn main() -> Result<(), Box<dyn Error>> {
    let content = fs::read_to_string("./inputs/day1.txt")?;

    let counts: Vec<u32> = content.lines().map(|x| x.parse::<u32>().unwrap()).collect();
    let mut map: HashMap<u32, u32> = HashMap::new();
    for count in counts {
        *map.entry(count).or_insert(0) += 1;
    }

    let mut sorted_vec: Vec<(u32, u32)> = Vec::new();

    for m in map.into_iter() {
        sorted_vec.push(m);
    }

    // sorted_vec.sort_by_key(|a| Reverse(a.1));
    sorted_vec.sort_by_key(|a| a.1);

    let ans: u32 = sorted_vec.iter().take(3).map(|a| a.0).product();

    println!("{ans}");
    Ok(())
}
