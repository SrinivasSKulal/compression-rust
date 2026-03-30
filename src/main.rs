use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};
use std::fmt::Debug;
use std::io;
#[derive(Debug)]
struct Node {
    left: Option<Box<Node>>,
    right: Option<Box<Node>>,
    freq: u64,
    symbol: Option<char>,
}
//Implementing traits on Node for binaryheap
impl Ord for Node {
    fn cmp(&self, other: &Self) -> Ordering {
        other.freq.cmp(&self.freq)
    }
}

impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Node {
    fn eq(&self, other: &Self) -> bool {
        self.freq == other.freq
    }
}

impl Eq for Node {}
fn main() {
    let mut text = String::new();
    println!("Enter  the text you  want to compress:");

    io::stdin()
        .read_line(&mut text)
        .expect("Failed to readline");
    let (coding, table) = huffman_coding(text);

    // println!("{}", coding);
    print_table(table.clone());

    let mut rev: HashMap<String, char> = HashMap::new();

    for (ch, string) in table.into_iter() {
        rev.insert(string, ch);
    }

    print_table(rev.clone());
    println!("{}", huffman_decoding(coding, rev));
}

fn buildtree(mut heap: BinaryHeap<Node>) -> Node {
    while heap.len() > 1 {
        let left = heap.pop().unwrap();
        let right = heap.pop().unwrap();
        let parent = Node {
            freq: left.freq + right.freq,
            symbol: None,
            left: Some(Box::new(left)),
            right: Some(Box::new(right)),
        };
        heap.push(parent);
    }
    heap.pop().unwrap()
}
fn buildheap(hash_vec: Vec<(&char, &u64)>) -> BinaryHeap<Node> {
    let mut heap = BinaryHeap::new();
    for (ch, frq) in hash_vec {
        heap.push(Node {
            freq: *frq,
            symbol: Some(*ch),
            left: None,
            right: None,
        });
    }
    heap
}

fn build_code(node: &Node, prefix: String, table: &mut HashMap<char, String>) {
    if let Some(c) = node.symbol {
        let code = if prefix.is_empty() {
            "0".to_string()
        } else {
            prefix
        };
        table.insert(c, code);
        return;
    }

    if let Some(ref left) = node.left {
        build_code(left, format!("{}0", prefix), table);
    }
    if let Some(ref right) = node.right {
        build_code(right, format!("{}1", prefix), table);
    }
}
fn get_frequency(txt: String) -> HashMap<char, u64> {
    let mut symbols: HashMap<char, u64> = HashMap::new();

    for i in txt.chars() {
        let count = symbols.entry(i).or_insert(0);
        *count += 1;
    }
    symbols
}

fn print_table<T: Debug, V: Debug>(table: HashMap<T, V>) {
    println!("===================================");

    println!("||   KEY        ||        VALUE   || ");
    for (key, value) in table.iter() {
        println!("||   {:?}         ||        {:?}      ||", *key, *value);
    }

    println!("===================================");
}
fn huffman_coding(txt: String) -> (String, HashMap<char, String>) {
    let re = get_frequency(txt.clone());

    let mut hash_vec: Vec<(&char, &u64)> = re.iter().collect();

    hash_vec.sort_by(|a, b| a.1.cmp(b.1));
    // println!("{:?}", hash_vec);
    let heap = buildheap(hash_vec);
    // println!("{:?}", heap);
    let root = buildtree(heap);

    let mut table: HashMap<char, String> = HashMap::new();
    // println!("{:?}", root);
    build_code(&root, String::new(), &mut table);
    // println!("{:?}", table);

    let mut coding = String::new();
    for ch in txt.chars() {
        coding = coding + table.get(&ch).unwrap();
        // println!("{}", table.get(&ch).unwrap());
    }

    (coding, table)
}

fn huffman_decoding(txt: String, table: HashMap<String, char>) -> String {
    let mut comp = String::new();
    let mut result = String::new();
    // println!("{:?}", table);
    for ch in txt.chars() {
        comp.push(ch);
        if let Some(c) = table.get(&comp) {
            result.push(*c);
            comp = String::new();
        }
    }
    result
}
