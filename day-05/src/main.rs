use std::{collections::{HashSet, VecDeque}, fs::File, io::{BufRead, BufReader}};

fn main() -> std::io::Result<()> {
  let file = File::open("src/input.txt")?;
  let reader = BufReader::new(file);
  let mut arr: Vec<String> = Vec::new();

  for line in reader.lines() {
    let line = line?;
    let input = line.trim();
    let mut input_string: String;
    input_string = input.replace("[", "");
    input_string = input_string.as_str().replace("]", "");
    let words = input_string.as_str().split_whitespace();
    for word in words {
      arr.push(word.to_string());
    }
  }

  // PART 1

  let mut number_set: HashSet<i64> = HashSet::new();

  // 3 Presses

  for i in &arr {
    for j in &arr {
      for k in &arr {
        let mut number = 0;
        number = parse_word(i.as_str(), number);
        number = parse_word(j.as_str(), number);
        number = parse_word(k.as_str(), number);
        number_set.insert(number);
      }
    }
  }

  // 2 Presses

  for i in &arr {
    for j in &arr {
      let mut number = 0;
      number = parse_word(i.as_str(), number);
      number = parse_word(j.as_str(), number);
      number_set.insert(number);
    }
  }

  // 1 Press

  for i in &arr {
    let mut number = 0;
    number = parse_word(i.as_str(), number);
    number_set.insert(number);
  }

  let mut sum = 0;
  
  for i in number_set {
    sum += i;
  }

  println!("Part 1: {}", sum);

  // PART 2

  let mut number_set_huge: HashSet<i64> = HashSet::new();

  let mut queue: VecDeque<(String, i64)> = VecDeque::new();

  for element in &arr {
    queue.push_front((element.to_string(), 0));

    while !queue.is_empty() {
      let (word, mut number) = queue.pop_front().unwrap();
      let temp = parse_word(word.as_str(), number);

      if temp < 10000 {
        number = temp;
        
        if number_set_huge.insert(number) {
          for v in &arr {
            queue.push_front((v.to_string(), number));
          }
        }
      }
    }
  }

  sum = 0;
  
  for i in number_set_huge {
    sum += i;
  }

  println!("Part 2: {}", sum);

  Ok(())
}

fn parse_word(s: &str, prev_number: i64) -> i64 {
  if s.contains("*") {
    times(s.to_string(), prev_number)
  }
  else if s.contains("/") {
    division(s.to_string(), prev_number)
  }
  else if s.contains("oct") {
    octal(prev_number)
  }
  else if s.contains("bksp") {
    backspace(prev_number)
  }
  else if s.contains("->") {
    reassign(s.to_string(), prev_number)
  }
  else {
    push(s.to_string(), prev_number)
  }
}

fn times(s: String, prev_number: i64) -> i64 {
  let words: Vec<&str> = s.split_inclusive("*").collect();
  let multiplicator = words[1].parse::<i64>().unwrap();
  prev_number*multiplicator
}

fn push(s: String, prev_number: i64) -> i64 {
  if prev_number == 0 {
    s.parse::<i64>().unwrap()
  }
  else {
    let mut s_new = prev_number.to_string();
    s_new.push_str(s.as_str());
    s_new.parse::<i64>().unwrap()
  }
}

fn division(s: String, prev_number: i64) -> i64 {
  let words: Vec<&str> = s.split_inclusive("/").collect();
  let divisor = words[1].parse::<i64>().unwrap();
  prev_number/divisor
}

fn reassign(s: String, prev_number: i64) -> i64 {
  let words: Vec<&str> = s.split("->").collect();
  let s_new = prev_number.to_string().replace(words[0], words[1]);
  s_new.parse::<i64>().unwrap()
}

fn octal(prev_number: i64) -> i64 {
  let octal_string: String = format!("{:o}", prev_number);
  octal_string.parse::<i64>().unwrap()
}

fn backspace(prev_number: i64) -> i64 {
  let mut s = prev_number.to_string();
  s.pop();
  if s == "" {
    0
  }
  else {
    s.parse::<i64>().unwrap()
  }
}
