use std::collections::{HashMap, VecDeque};
use std::io;



#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Cube {
    state: [u8; 24],
}
// 0: Orange
// 1: Green
// 2: Red
// 3: Blue
// 4: White
// 5: Yellow

// Orange is the front and white on top. To find the right orientation,
// find the cublet that has yellow on the bottom and red and blue on the sides.
// Make sure this is in the bottom left back corner and then enter the numbers from there, keeping this orientation.

const R: [usize; 24] = [
    0, 21, 2, 23, 6, 4, 7, 5, 19, 9, 17, 11, 12, 13, 14, 15, 16, 1, 18, 3, 20, 10, 22, 8,
];
const L: [usize; 24] = [
    16, 1, 18, 3, 4, 5, 6, 7, 8, 22, 10, 20, 14, 12, 15, 13, 11, 17, 9, 19, 0, 21, 2, 23,
];
const U: [usize; 24] = [
    4, 5, 2, 3, 8, 9, 6, 7, 12, 13, 10, 11, 0, 1, 14, 15, 18, 16, 19, 17, 20, 21, 22, 23,
];

const F: [usize; 24] = [
    2, 0, 3, 1, 18, 5, 19, 7, 8, 9, 10, 11, 12, 20, 14, 21, 16, 17, 15, 13, 6, 4, 22, 23,
];
const B: [usize; 24] = [
    0, 1, 2, 3, 4, 23, 6, 22, 10, 8, 11, 9, 17, 13, 16, 15, 5, 7, 18, 19, 20, 21, 12, 14,
];

impl Cube {
    fn new() -> Self {
        Cube {
            state: [
                0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5,
            ],
        }
    }
    fn applied(&self, m: &[usize; 24], clockwise: bool) -> Cube {
        let mut new_state = self.state;
        for i in 0..24 {
            if clockwise {
                new_state[i] = self.state[m[i]];
            } else {
                new_state[m[i]] = self.state[i];
            }
        }
        Cube { state: new_state }
    }

    fn neighbors(&self) -> Vec<(Cube, &'static str)> {
    vec![
        (self.r(),"R"),
        (self.rp(),"R'"),
        // (self.l(),"L"),
        // (self.lp(),"L'"),
        (self.u(),"U"),
        (self.up(),"U'"),
        (self.f(),"F"),
        (self.fp(),"F'"),
        // (self.b(),"B"),
        // (self.bp(),"B'"),
    ]
}

    fn r(&self) -> Cube {
        self.applied(&R, true)
    }
    fn rp(&self) -> Cube {
        self.applied(&R, false)
    }
    fn l(&self) -> Cube {
        self.applied(&L, true)
    }
    fn lp(&self) -> Cube {
        self.applied(&L, false)
    }
    fn f(&self) -> Cube {
       self.applied(&F, true)
    }
    fn fp(&self) -> Cube {
       self.applied(&F, false)
    }
    fn b(&self) -> Cube {
       self.applied(&B, true)
    }
    fn bp(&self) -> Cube {
       self.applied(&B, false)
    }
    fn u(&self) -> Cube {
       self.applied(&U, true)
    }
    fn up(&self) -> Cube {
       self.applied(&U, false)
    }
}

fn main() {

    
    println!("Insert the current state of the cube: ");
    let mut input_string = String::new();
    
    io::stdin().read_line(&mut input_string).expect("Not valid string");
    
    let parsed_vector: Vec<u8> = input_string.trim().split(",").map(|x| x.trim()).map(|x| x.parse::<u8>().expect("Could not parse number")).collect();
    
    
    if parsed_vector.len() != 24 {
        eprintln!("Error: State must contain exactly 24 numbers.");
        return;
    }

    let start_state: [u8; 24] = parsed_vector.try_into().unwrap();
    let start_cube = Cube {state: start_state};

    let mut queue = VecDeque::new();
    
    let solved_cube = Cube::new();

    let mut came_from = HashMap::new();

    queue.push_back(start_cube);
    came_from.insert(start_cube, None); // Start node has no parent

    println!("Solving...");
    let mut found = false;

    while let Some(current_cube) = queue.pop_front(){
        if current_cube == solved_cube {

            let mut path = Vec::new();
            let mut curr = current_cube;

            while let Some(Some((parent, m))) = came_from.get(&curr){
                path.push(*m);
                curr = *parent;
            }
            path.reverse();

            if path.is_empty() {
                println!("Cube is already solved");
            } else{
                println!("Found solution in {} moves!", path.len());
                println!("Moves: {}", path.join(" "));
            }
            found = true;
            break;
        }

        for (next_cube, m) in current_cube.neighbors(){
            if !came_from.contains_key(&next_cube) {
                came_from.insert(next_cube, Some((current_cube, m)));
                queue.push_back(next_cube);
            }
        }
    }
    if !found {
        println!("No solution found. Check if the provided state is valid.");
    }
}
