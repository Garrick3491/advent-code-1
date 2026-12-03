use std::fs;

fn main() {
    // get input from file
    let list = fs::read_to_string("input.txt").unwrap();

    let mut counts = [0; 1000000];

    // loop through and count each time it appears in the list
    for line in list.lines() {
        // count the number of times the number appears in the list. store count and id
        let id: usize = line.parse().unwrap();
        counts[id] += 1;
    }

    let mut pairs: Vec<(usize, usize)> = counts.iter().enumerate().map(|(id, &count)| (id, count)).collect();
    // sort by count, biggest first
    pairs.sort_by(|a, b| b.1.cmp(&a.1));

    println!("Top 3: {:?}", pairs[0].0 * pairs[1].0 * pairs[2].0);
}
