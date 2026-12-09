use std::{collections::{HashMap, HashSet, VecDeque}, fs::File, io::{BufRead, BufReader}};

#[derive(Debug, Clone)]
enum InstructionSet {
    IsAt {x: i64, y: i64},
    IsBetween {a: String, b: String},
    IsExtensionOf {a: String, b:String},
    IsFrom {a: String, x_diff: i64, y_diff: i64},
}

fn main() -> std::io::Result<()> {
  let file = File::open("src/input.txt")?;
  let reader = BufReader::new(file);
  let mut instructions: HashMap<String, Vec<InstructionSet>> = HashMap::new();

  for line in reader.lines() {
    let line = line?;
    let input = line.trim();
    if input.contains("is at") {
      let words: Vec<&str> = input.split(" is at ").collect();
      let variable = words[0];
      let coords: Vec<&str> = words[1].split(",").collect();
      let new_entry = InstructionSet::IsAt { x: coords[0].parse::<i64>().unwrap(), y: coords[1].parse::<i64>().unwrap()};
      instructions.entry(variable.to_string()).or_insert(vec![]).push(new_entry);
    }
    else if input.contains("from") {
      let mut words: Vec<&str> = input.split(" is ").collect();
      let variable = words[0];
      words = words[1].split(" from ").collect();
      let coords: Vec<&str> = words[0].split(",").collect();
      let rel_point = words[1];
      let new_entry_var = InstructionSet::IsFrom { a: rel_point.to_string(), x_diff: coords[0].parse::<i64>().unwrap(), y_diff: coords[1].parse::<i64>().unwrap()};
      let new_entry_rel = InstructionSet::IsFrom { a: variable.to_string(), x_diff: -coords[0].parse::<i64>().unwrap(), y_diff: -coords[1].parse::<i64>().unwrap()};
      instructions.entry(variable.to_string()).or_insert(vec![]).push(new_entry_var);
      instructions.entry(rel_point.to_string()).or_insert(vec![]).push(new_entry_rel);
    }
    else if input.contains("between") {
      let words: Vec<&str> = input.split(" is between ").collect();
      let variable = words[0];
      let rel_points: Vec<&str> = words[1].split(" and ").collect();
      let new_entry_var = InstructionSet::IsBetween { a: rel_points[0].to_string(), b: rel_points[1].to_string() };
      let new_entry_a = InstructionSet::IsExtensionOf { a: rel_points[1].to_string(), b: variable.to_string() };
      let new_entry_b = InstructionSet::IsExtensionOf { a: rel_points[0].to_string(), b: variable.to_string() };
      instructions.entry(variable.to_string()).or_insert(vec![]).push(new_entry_var);
      instructions.entry(rel_points[0].to_string()).or_insert(vec![]).push(new_entry_a);
      instructions.entry(rel_points[1].to_string()).or_insert(vec![]).push(new_entry_b);
    }
  }

  let mut relevant_instructions: HashMap<String, Vec<InstructionSet>> = HashMap::new();
  let mut queue: VecDeque<&str> = VecDeque::new();
  let mut added: HashSet<String> = HashSet::new();
  queue.push_back("SHOVEL");
  added.insert("SHOVEL".to_string());

  while !queue.is_empty() {
    let curr = queue.pop_front().unwrap();
    let instructions = instructions.get(curr).unwrap();
    let instrucions_clone = instructions.clone();
    relevant_instructions.insert(curr.to_string(), instrucions_clone);

    for instr in instructions.iter() {
      match instr {
        InstructionSet::IsAt { x: _, y: _ } => {
          continue;
        },
        InstructionSet::IsBetween { a, b } => {
          if !added.contains(a) {
            queue.push_back(a);
            added.insert(a.to_string());
          }
          if !added.contains(b) {
            queue.push_back(b);
            added.insert(b.to_string());
          }
        },
        InstructionSet::IsExtensionOf { a, b } => {
          if !added.contains(a) {
            queue.push_back(a);
            added.insert(a.to_string());
          }
          if !added.contains(b) {
            queue.push_back(b);
            added.insert(b.to_string());
          }
        },
        InstructionSet::IsFrom { a, x_diff: _, y_diff: _ } =>  {
          if !added.contains(a) {
            queue.push_back(a);
            added.insert(a.to_string());
          }
        },
      }
    }
    
  }

  // println!("{:?}", relevant_instructions);
  println!("Size of instruction_map: {}", relevant_instructions.keys().count());

  let mut coord_map:HashMap<String, (i64, i64)> = HashMap::new();

  for (s, instructions) in &relevant_instructions {
    for instr in instructions {
      if let InstructionSet::IsAt { x, y } = instr {
        coord_map.insert(s.to_string(), (*x, *y));
      }
    }
  }

  let mut coord_map_prev = coord_map.clone();

  while !coord_map.contains_key("SHOVEL") {
    for (s, instructions) in &relevant_instructions {
      for instr in instructions {
        match instr {
          InstructionSet::IsAt { x: _, y: _ } => {
            continue;
          },
          InstructionSet::IsBetween { a, b } => {
            if coord_map.contains_key(a) && coord_map.contains_key(b) {
              let coords_a = coord_map.get(a).unwrap();
              let coords_b = coord_map.get(b).unwrap();

              coord_map.insert(s.to_string(), ((coords_a.0 + coords_b.0) / 2, (coords_a.1 + coords_b.1) / 2));
            }
          },
          InstructionSet::IsExtensionOf { a, b } => {
            if coord_map.contains_key(a) && coord_map.contains_key(b) {
              let coords_a = coord_map.get(a).unwrap();
              let coords_b = coord_map.get(b).unwrap();
              
              coord_map.insert(s.to_string(), ((coords_b.0 - coords_a.0) + coords_b.0, (coords_b.1 - coords_a.1) + coords_b.1));
            }
          },
          InstructionSet::IsFrom { a, x_diff, y_diff } => {
            if coord_map.contains_key(a) {
              let coords_a = coord_map.get(a).unwrap();

              coord_map.insert(s.to_string(), (coords_a.0 + x_diff, coords_a.1 + y_diff));
            }
          },
        }
      }
    }
    if coord_map == coord_map_prev {
      break;
    }
    else {
      //println!("{:?}", coord_map);
    }
    coord_map_prev = coord_map.clone();
  }

  if let Some(value) = coord_map.get("SHOVEL") {
    println!("Found SHOVEL at {:?}", value);
  }

  Ok(())
}