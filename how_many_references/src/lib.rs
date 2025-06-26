pub use std::rc::Rc;

#[derive(Debug, Clone)]
pub struct Node {
    pub ref_list: Vec<Rc<String>>,
}

impl Node {
    pub fn new(ref_list: Vec<Rc<String>>) -> Node {
        Node { ref_list: ref_list }
    }
    pub fn add_element(&mut self, element: Rc<String>) {
        self.ref_list.push(element.clone());
        // println!("{:?}", self);
        // println!("{:?}", element);

    }
    pub fn rm_all_ref(&mut self, element: Rc<String>) {
        // drop(element);
        let mut new_vec = vec![];
        for i in &self.ref_list {
            if  !Rc::ptr_eq(i ,&element) {
                new_vec.push(i.clone())
            }
        }

        self.ref_list = new_vec;

        // drop(&element);
        // drop(&element);

        //  println!("{:?}", Rc::strong_count(&element));

    }
}

pub fn how_many_references(ref_list: &Rc<String>) -> usize {
        // println!("{:?}", Rc::strong_count(ref_list));
        Rc::strong_count(ref_list)
}