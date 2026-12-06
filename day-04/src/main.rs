use std::{fs::File, io::{BufRead, BufReader}};

fn main() -> std::io::Result<()> {
  let file = File::open("src/input.txt")?;
  let reader = BufReader::new(file);
  let mut sum = 0;
  let mut s = String::new();

  // PART 1

  for line in reader.lines() {
    let line = line?;
    let chars = line.trim();
    sum += barcode_reader(chars);
    s.push_str(chars);
  }

  println!("Part 1: {}", sum);

  // PART 2

  sum = barcode_reader(&s);
  
  println!("Part 2: {}", sum);

  Ok(())
}

fn barcode_reader(chars: &str) -> usize {
  let n = chars.len();
  let mut sum = 0;

  for i in 1..n+1 {
    let mut index;
    let mut sets: Vec<char> = Vec::new();
    let mut b = true;
    
    for j in 0..i {
      index = j;

      while index < n {
        if sets.get(j) == None {
          sets.push(chars.chars().nth(index).unwrap());
        }
        else if *sets.get(j).unwrap() == '?' {
          sets[j] = chars.chars().nth(index).unwrap();
        }
        else if *sets.get(j).unwrap() != chars.chars().nth(index).unwrap()
          && chars.chars().nth(index).unwrap() != '?' {
          b = false;
          break;
        }
        index += i;
      }

      if !b {
        break;
      }
    }

    if b {
      sum = i;
      break;
    }
  }

  sum
}