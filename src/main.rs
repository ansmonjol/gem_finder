use std::io;

use num_derive::FromPrimitive;
use num_traits::FromPrimitive;
use rand::Rng;

const LUCK_OF_HAVING_A_GEM: i8 = 10; // %

#[derive(Debug, FromPrimitive)]
enum Gem {
    Diamond = 1,
    Emerald = 2,
    Ruby = 3,
    Sapphire = 4,
    Opal = 5,
    Pearl = 6,
    Amethyst = 7,
    Topaz = 8,
}

fn main() {
    println!("Generating playground...");
    let mut playground: [[i8; 5]; 5] = [[0; 5]; 5];
    let mut number_of_gems_to_find: i8 = 0;

    for i in 0..5 {
        for j in 0..5 {
            let luck_of_having_a_gem: i8 = rand::rng().random_range(0..=100);

            if luck_of_having_a_gem < LUCK_OF_HAVING_A_GEM {
                playground[i][j] = rand::rng().random_range(1..=8);
                number_of_gems_to_find += 1;
            }
        }
    }

    println!(
        "\x1b[37mGive the x and y coordinates between 0 and 4 to find the gem: e.g. '2 3' separated with a space\x1b[0m"
    );

    while number_of_gems_to_find > 0 {
        println!(
            "\x1b[37mNumber of gems to find: {}\x1b[0m",
            number_of_gems_to_find
        );
        let mut coordinates = String::new();

        io::stdin()
            .read_line(&mut coordinates)
            .expect("Failed to read line");

        let parts = coordinates.split_whitespace().collect::<Vec<&str>>();
        if parts.len() != 2 {
            println!("\x1b[31mTwo numbers are required, separated with a space\x1b[0m\n");
            continue;
        }

        let (x, y) = match (parts[0].parse::<i32>(), parts[1].parse::<i32>()) {
            (Ok(x), Ok(y)) => (x, y),
            (_, _) => {
                println!(
                    "\x1b[31mInvalid coordinates: {}, should be between 0 and 4\x1b[0m\n",
                    coordinates
                );
                continue;
            }
        };

        if x < 0 || x > 4 || y < 0 || y > 4 {
            println!(
                "\x1b[31mInvalid coordinates: {} {}, should be between 0 and 4\x1b[0m\n",
                x, y
            );
            continue;
        }

        let data_at_coordinates = playground[x as usize][y as usize];

        if data_at_coordinates != 0 {
            println!(
                "\x1b[32mYou found a {:?}!\x1b[0m \n",
                Gem::from_i8(data_at_coordinates).unwrap()
            );
            playground[x as usize][y as usize] = 0;
            number_of_gems_to_find -= 1;
        } else {
            println!(
                "\x1b[31mNo gem found at coordinates: {} {}, keep digging!\x1b[0m \n",
                x, y
            );
            // Check if any value in this line is not 0
            if playground[x as usize].iter().all(|&i| i == 0) {
                println!("\x1b[33mThere are no gems in this line, try another one!\x1b[0m \n");
            }
        }
    }

    println!("You found all the gems! 🎉");
}
