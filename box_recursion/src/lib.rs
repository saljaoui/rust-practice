#[derive(Debug, Clone)]
pub struct WorkEnvironment {
    pub grade: Link,
}

// pub type Link = std::option::Option;

// use std::rc::Rc;
// use std::cell::RefCell;

pub type Link = Option<Box<Worker>>;


#[derive(Debug, PartialEq, Clone)]
pub struct Worker {
    pub role: String,
    pub name: String,
    pub next: Link,
}

impl WorkEnvironment {
    pub fn new() -> WorkEnvironment {
        WorkEnvironment {
            grade: None
        }
    }
    pub fn add_worker(&mut self, role: String, name: String) {
        // let next = Some(Box::new(Worker{}));
        // println!("{:?}",  self);
        if self.grade == None {
            self.grade = Some(Box::new(Worker{
            role: role,
            name: name,
            next: None
        }));
    } else {
        let next = self.grade.clone();
        // println!("{:?}",  next);
        self.grade = Some(Box::new(Worker{
            role: role,
            name: name,
            next: next
        }))
    }
    // println!("{:?}",  self);
    }
    pub fn remove_worker(&mut self) -> Option<String> {
        println!("{:?}", self);
        self.grade = self.grade.clone()?.next;
        // println!("{:?}", self);
        // self = self.grade;
        None
    }
    pub fn last_worker(&self) -> Option<(String, String)> {
        // println!("{:?}",  self.grade.clone()?.role);
        Some((self.grade.clone()?.name, self.grade.clone()?.role))
    }
}