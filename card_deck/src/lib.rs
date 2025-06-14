use rand::Rng;

#[derive(Debug, PartialEq, Clone)]
pub enum Suit {
    Heart,
    Diamond,
    Spade,
    Club
}

#[derive(Debug, PartialEq, Clone)]
pub enum Rank {
    Ace,
    King,
    Queen,
    Jack,
    Number(u8)
}

impl Suit {
    pub fn random() -> Suit {
        match rand::random_range(0..=3) {
            0 => Suit::Heart,
            1 => Suit::Diamond,
            2 => Suit::Spade,
            3 => Suit::Club,
            _ => todo!(),
        }
    }

    pub fn translate(value: u8) -> Option<Suit> {
        match value {
            1 => Some(Suit::Heart),
            2 => Some(Suit::Diamond),
            3 => Some(Suit::Spade),
            4 => Some(Suit::Club),
            _ => None,
        }
    }
}

impl Rank {
    pub fn random() -> Rank {
        match rand::random_range(1..=13) {
            1 => Rank::Ace,
            2..=10 => Rank::Number(rand::random_range(2..=10)),
            11 => Rank::Jack,
            12 => Rank::Queen,
            13 => Rank::King,
            _ => todo!(),
        }
    }

    pub fn translate(value: u8) -> Option<Rank> {
        match value {
            1 => Some(Rank::Ace),
            2..=10 => Some(Rank::Number(value)),
            11 => Some(Rank::Jack),
            12 => Some(Rank::Queen),
            13 => Some(Rank::King),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Card {
    pub suit: Suit,
    pub rank: Rank,
}

impl Card {
    pub fn new(suit: Suit, rank: Rank) -> Card {
        Card { suit, rank }
    }

    pub fn random() -> Card {
        Card {
            suit: Suit::random(),
            rank: Rank::random(),
        }
    }
}

pub fn winner_card(card: &Card) -> bool {
    card.suit == Suit::Spade && card.rank == Rank::Ace
}