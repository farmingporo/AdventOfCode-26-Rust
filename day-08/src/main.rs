use std::{fs::File, io::{BufRead, BufReader}};

fn main() -> std::io::Result<()> {
  let file = File::open("src/input.txt")?;
  let mut reader = BufReader::new(file);
  let mut seed_string = String::new();
  let mut start_string = String::new();
  let mut length_string = String::new();

  reader.read_line(&mut seed_string)?;
  reader.read_line(&mut start_string)?;
  reader.read_line(&mut length_string)?;

  let mut seed = seed_string.replace("Seed: ", "").trim().to_string();
  let seed_length = seed.len() as i64;
  let mut start = start_string.replace("Password start: ", "").trim().parse::<i64>().unwrap();
  let length = length_string.replace("Password length: ", "").trim().parse::<i64>().unwrap();

  // PART 1

  let mut n = 1;

  while seed.len() < (start + length) as usize {
    let appendix = &seed[n-1..2*n-1];
    let rev_appendix = appendix.chars().rev().collect::<String>();
    seed.push_str(&rev_appendix);
    n += 1;
  }

  println!("Password Part 1: {}", &seed[(start-1) as usize..(start+length-1) as usize]);

  // PART 2

  let mut lookup_table: Vec<i64> = Vec::new();
  start = start + 100000000000000;

  for i in 1..{
    lookup_table.push(i*(i+1)/2 + seed_length);
    if i*(i+1)/2 + seed_length > start+length {
      break;
    }
  }

  let mut final_string = "".to_string();

  for i in start..start+length {
    let mut current_index = i;
    while current_index > seed_length {
      let lookup_index = lookup(&lookup_table, current_index);
      current_index = lookup_index + (&lookup_table[(lookup_index-1) as usize] - current_index);
      println!("Current lookup: {}", current_index);
    }
    final_string.push_str(&seed[(current_index-1) as usize .. (current_index) as usize]);
  }

  println!("Password Part 2: {}", final_string);

  Ok(())
}

fn lookup(table: &Vec<i64>, index: i64) -> i64 {
  for i in 1..=table.len() {
    if table[i-1] >= index {
      println!("Return {}", i);
      return i as i64;
    }
  }
  -1
}