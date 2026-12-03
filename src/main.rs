use std::fs;
use std::collections::HashMap;

struct IdCounts {
    counts: HashMap<usize, usize>,
}

impl IdCounts {
    fn from_input(input: &str) -> IdCounts {
        let mut counts = HashMap::new();
        for line in input.lines() {
            let id: usize = line.parse().unwrap();
            counts.insert(id, counts.get(&id).unwrap_or(&0) + 1);
        }
        IdCounts { counts }
    }
    fn most_common_three(&self) -> usize {
        let mut pairs: Vec<(usize, usize)> = self.counts.iter().map(|(&id, &count)| (id, count)).collect();
        pairs.sort_by(|a, b| b.1.cmp(&a.1));
        pairs[0].0 * pairs[1].0 * pairs[2].0
    }
    fn least_common_three(&self) -> usize {
        let mut pairs: Vec<(usize, usize)> = self.counts.iter().map(|(&id, &count)| (id, count)).collect();
        pairs.sort_by(|a, b| a.1.cmp(&b.1));
        pairs[0].0 * pairs[1].0 * pairs[2].0
    }
}

fn main() {
    // get input from file
    let list = fs::read_to_string("input.txt").unwrap();

    let id_counts = IdCounts::from_input(&list);
    println!("Most common three: {:?}", id_counts.most_common_three());
    println!("Least common three: {:?}", id_counts.least_common_three());
}
