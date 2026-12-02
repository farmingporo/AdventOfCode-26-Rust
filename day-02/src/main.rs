use std::{collections::HashMap, fs::File, io::{BufRead, BufReader}};

fn main() -> std::io::Result<()> {
    let file = File::open("src/input.txt")?;
    let reader = BufReader::new(file);

    for line in reader.lines() {
      let line = line?;
      let chars = line.trim();

      // PART 1

      let mut sum: i64 = 0;
      let mut curr = 1; // since we start on 'r'

      for c in chars.chars() {
        let mut n = 0;

        if c == 'r' {
          n = 1 - curr;
          curr = 1;
        }
        else if c == 'o' {
          n = 2 - curr;
          curr = 2;
        }
        else if c == 'y' {   
          n = 3 - curr;
          curr = 3;
        }
        else if c == 'g' { 
          n = 4 - curr;
          curr = 4;  
        }
        else if c == 'b' {
          n = 5 - curr;
          curr = 5; 
        }
        else if c == 'v' {
          n = 6 - curr;
          curr = 6;
        }

        if n <= 0 {
          n += 6;
        }
        sum += n;
      }

      println!("Part 1: {}", sum);

      // PART 2

      let mut map: HashMap<char, i64> = HashMap::new();
      sum = 1; // Initial +1 to compensate the +5 after 'v' and the missing +6 before 'r'

      for c in chars.chars() {
        *map.entry(c).or_insert(0) += 1;
      }

      for key in ['r', 'o', 'y', 'g', 'b', 'v'] {
        let opt = map.get(&key);

        if opt != None {
          sum += (opt.unwrap()-1)*6;
          sum += 5;
        }
        else {
          sum -= 1;
        }
      }

      println!("Part 2: {}", sum);
    }

    Ok(())
}
