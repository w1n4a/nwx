#![allow(dead_code)]

use colors_rs::Color as rColor;
use std::io::{self, Write};
use std::thread;
use std::time::Duration;

#[cfg(feature = "images")]
use viuer::{Config, print_from_file};

pub enum Color {
    Red,
    Green,
    Yellow,
    Purple,
    Blue,
    White,
}

pub struct Character {
    pub name: String,
    pub speed: u8,
    pub color: Color,
}

pub struct Player;

pub trait RolePlay {
    fn say(&self, text: &str);
    fn choose(&self, text: &str, choose: &[&str]) -> usize;
    #[cfg(feature = "images")]
    fn image(&self, path: &str);
}

impl Character {
    pub fn new(name: &str, speed: u8, color: Color) -> Self {
        Self {
            name: name.to_string(),
            speed,
            color,
        }
    }
}

impl Player {
    pub fn new(speed: u8, color: Color) -> Character {
        match color {
            Color::Red => print!("{}", "Type your name: ".red()),
            Color::Blue => print!("{}", "Type your name: ".blue()),
            Color::Green => print!("{}", "Type your name: ".green()),
            Color::Purple => print!("{}", "Type your name: ".purple()),
            Color::Yellow => print!("{}", "Type your name: ".yellow()),
            Color::White => print!("{}", "Type your name: ".white()),
        }
        io::stdout().flush().unwrap();

        let mut buf = String::new();
        io::stdin().read_line(&mut buf).unwrap();

        Character {
            name: buf.trim().to_string(),
            speed,
            color,
        }
    }
}

impl RolePlay for Character {
    fn say(&self, text: &str) {
        match self.color {
            Color::Red => print!("{}: ", self.name.red()),
            Color::Blue => print!("{}: ", self.name.blue()),
            Color::Green => print!("{}: ", self.name.green()),
            Color::Purple => print!("{}: ", self.name.purple()),
            Color::Yellow => print!("{}: ", self.name.yellow()),
            Color::White => print!("{}: ", self.name.white()),
        };
        io::stdout().flush().unwrap();
        for c in text.chars() {
            print!("{}", c);
            io::stdout().flush().unwrap();
            thread::sleep(Duration::from_millis(self.speed.into()));
        }
        print!("\n");
    }
    fn choose(&self, text: &str, choose: &[&str]) -> usize {
        let mut prt = String::from('[');
        let mut buf: String = String::new();

        prt.push_str(&choose.join("/"));
        prt.push_str(&format!("] (type 1-{})", choose.len()));

        match self.color {
            Color::Red => print!("{}: {} {}\n", self.name.red(), text, prt),
            Color::Blue => print!("{}: {} {}\n", self.name.blue(), text, prt),
            Color::Green => print!("{}: {} {}\n", self.name.green(), text, prt),
            Color::Purple => print!("{}: {} {}\n", self.name.purple(), text, prt),
            Color::Yellow => print!("{}: {} {}\n", self.name.yellow(), text, prt),
            Color::White => print!("{}: {} {}\n", self.name.white(), text, prt),
        };
        io::stdout().flush().unwrap();
        io::stdin().read_line(&mut buf).unwrap();

        let pos: usize = match buf.trim().parse() {
            Ok(i) => i,
            Err(_) => return self.choose(text, choose),
        };

        let answ = match choose.get(pos - 1) {
            Some(_) => pos - 1,
            None => return self.choose(text, choose),
        };

        answ
    }
    #[cfg(feature = "images")]
    fn image(&self, path: &str) {
        match self.color {
            Color::Red => println!("{}:", self.name.red()),
            Color::Blue => println!("{}:", self.name.blue()),
            Color::Green => println!("{}:", self.name.green()),
            Color::Purple => println!("{}:", self.name.purple()),
            Color::Yellow => println!("{}:", self.name.yellow()),
            Color::White => println!("{}:", self.name.white()),
        };

        match print_from_file(
            path,
            &Config {
                absolute_offset: false,
                ..Default::default()
            },
        ) {
            Ok(_) => {}
            Err(_) => println!("Photo dont load.."),
        };
    }
}
