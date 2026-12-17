# nwx
A simple terminal novella engine for rust

## Character
Novella character

```rust
use nwx::{Color, Character}

fn main() {
    let chr = Character::new("Jason", 120, Color::Blue); //name, speed, color name
}
```

## Player
Novella player

```rust
use nwx::{Color, Character}

fn main() {
    let chr = Player::new(120, Color::Blue); //speed, color name
}
```


## `say`
Says your text

```rust
use nwx::{Color, Character}

fn main() {
    let chr = Character::new("Jason", 120, Color::Blue); //name, speed, color name
    chr.say("Hello!");
}
```

## `choose`
Says a question

```rust
use nwx::{Color, Character}

fn main() {
    let chr = Character::new("Jason", 120, Color::Blue); //name, speed, color name

    let answ = chr.choose("Wats up?", &["Bad", "Nice", "Normal"]); //return usize
    if answ == 0 {
        chr.say("Are you okay?");
    };
}
```

## `image`
Prints your image

```rust
use nwx::{Color, Character}

fn main() {
    let chr = Character::new("Jason", 120, Color::Blue); //name, speed, color name
    chr.image("src/photo.jpg"); //path
}
```

## License
Project use **MIT** license
