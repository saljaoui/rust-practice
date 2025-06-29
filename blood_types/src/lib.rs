#[derive(Debug, PartialEq, Eq, Clone, PartialOrd, Ord)]
pub enum Antigen {
	A,
	AB,
	B,
	O,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone)]
pub enum RhFactor {
	Positive,
	Negative,
}

#[derive(PartialEq, Eq, PartialOrd, Clone)]
pub struct BloodType {
	pub antigen: Antigen,
	pub rh_factor: RhFactor,
}

use std::cmp::{Ord, Ordering};

use std::str::FromStr;

impl FromStr for Antigen {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.contains("AB") && s.len() == 3 {
            return Ok(Antigen::AB);
        } else if s.contains("A") && s.len() == 2 {
            return Ok(Antigen::A);
        } else if s.contains("B") && s.len() == 2 {
            return Ok(Antigen::B);
        } else if s.contains("O") && s.len() == 2 {
            return Ok(Antigen::O);
        }
        Err(format!("Invalid blood Antigen: {}", s))
    }
}

impl FromStr for BloodType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let antigen: Antigen = s.parse().unwrap();
        let rh_factor: RhFactor = s.parse().unwrap();
                println!("{:?}", antigen);
        println!("{:?}", rh_factor);
        Ok(BloodType {
            antigen: antigen, 
            rh_factor: rh_factor
        })
    }
}

impl FromStr for RhFactor {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.contains("+") {
            return Ok(RhFactor::Positive);
        } else if s.contains("-") {
            return Ok(RhFactor::Negative);
        }
        Err(format!("Invalid blood Negative: {}", s))
    }
}

impl Ord for BloodType {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.antigen.clone(), self.rh_factor.clone()).cmp(&(other.antigen.clone(), other.rh_factor.clone()))
    }
}

use std::fmt::{self, Debug};

impl Debug for BloodType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut soufian = String::new();
        if self.rh_factor == RhFactor::Positive {
            soufian.push_str("+")
        } else {
            soufian.push_str("-")
        }
        write!(f, "{:?}{}", self.antigen, soufian)
    }
}

impl BloodType {
	pub fn can_receive_from(&self, other: &Self) -> bool {
        let res = (&self).donors();
        // println!("{:?}", res);
        for i in res {
        // println!("{:?}", i);
        if i.cmp(&other) == Ordering::Equal {
            return true
        }
        }
        false
	}

	pub fn donors(&self) -> Vec<Self> {
        let all_types = vec![
        BloodType { antigen: Antigen::O, rh_factor: RhFactor::Negative },
        BloodType { antigen: Antigen::O, rh_factor: RhFactor::Positive },
        BloodType { antigen: Antigen::A, rh_factor: RhFactor::Negative },
        BloodType { antigen: Antigen::A, rh_factor: RhFactor::Positive },
        BloodType { antigen: Antigen::B, rh_factor: RhFactor::Negative },
        BloodType { antigen: Antigen::B, rh_factor: RhFactor::Positive },
        BloodType { antigen: Antigen::AB, rh_factor: RhFactor::Negative },
        BloodType { antigen: Antigen::AB, rh_factor: RhFactor::Positive },
        ];
    if self.cmp(&all_types[0]) == Ordering::Equal {
        return vec![all_types[0].clone()];
    } else if self.cmp(&all_types[1]) == Ordering::Equal {
        return vec![all_types[1].clone(), all_types[0].clone()];
    } if self.cmp(&all_types[2]) == Ordering::Equal {
        return vec![all_types[2].clone(), all_types[0].clone()];
    } else if self.cmp(&all_types[3]) == Ordering::Equal {
        return vec![all_types[3].clone(), all_types[2].clone(), all_types[1].clone(), all_types[0].clone()];
    } else if self.cmp(&all_types[4]) == Ordering::Equal {
        return vec![all_types[4].clone(), all_types[0].clone()];
    } else if self.cmp(&all_types[5]) == Ordering::Equal {
        return vec![all_types[5].clone(), all_types[4].clone(), all_types[1].clone(), all_types[0].clone()];
    } else if self.cmp(&all_types[6]) == Ordering::Equal {
        return vec![all_types[6].clone(), all_types[2].clone(), all_types[4].clone(), all_types[0].clone()];
    } else if self.cmp(&all_types[7]) == Ordering::Equal {
        return all_types.clone();
    }
    all_types.clone()
	}

pub fn recipients(&self) -> Vec<BloodType> {
    let all_types = vec![
        BloodType { antigen: Antigen::O, rh_factor: RhFactor::Negative },
        BloodType { antigen: Antigen::O, rh_factor: RhFactor::Positive },
        BloodType { antigen: Antigen::A, rh_factor: RhFactor::Negative },
        BloodType { antigen: Antigen::A, rh_factor: RhFactor::Positive },
        BloodType { antigen: Antigen::B, rh_factor: RhFactor::Negative },
        BloodType { antigen: Antigen::B, rh_factor: RhFactor::Positive },
        BloodType { antigen: Antigen::AB, rh_factor: RhFactor::Negative },
        BloodType { antigen: Antigen::AB, rh_factor: RhFactor::Positive },
    ];

    if self.cmp(&all_types[1]) == Ordering::Equal {
        return vec![ all_types[1].clone(), all_types[3].clone(), all_types[5].clone(), all_types[7].clone()];
    } else if self.cmp(&all_types[2]) == Ordering::Equal {
        return vec![ all_types[2].clone(), all_types[3].clone(), all_types[6].clone(), all_types[7].clone()];
    } else if self.cmp(&all_types[3]) == Ordering::Equal {
        return vec![ all_types[3].clone(), all_types[7].clone()];
    } else if self.cmp(&all_types[4]) == Ordering::Equal {
        return vec![ all_types[4].clone(), all_types[5].clone(), all_types[6].clone(), all_types[7].clone()];
    } else if self.cmp(&all_types[5]) == Ordering::Equal {
        return vec![ all_types[5].clone(), all_types[7].clone()];
    } else if self.cmp(&all_types[6]) == Ordering::Equal {
        return vec![ all_types[6].clone(), all_types[7].clone()];
    } else if self.cmp(&all_types[7]) == Ordering::Equal {
        return vec![ all_types[7].clone()];
    }
    all_types.clone()
}
}