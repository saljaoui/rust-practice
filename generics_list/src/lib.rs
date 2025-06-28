#[derive(PartialEq, Clone, Debug)]
pub struct List<T> {
    pub head: Option<Node<T>>,
}

#[derive(PartialEq, Clone, Debug)]
pub struct Node<T> {
    pub value: T,
    pub next: Option<Box<Node<T>>>,
}

impl<T: std::cmp::PartialEq+ std::fmt::Debug> List<T> {
   pub fn new() -> List<T> {
        List { 
            head: None
        }
    }

    pub fn push(&mut self, value: T) {
        if self.head == None {
            self.head = Some(Node{
            value: value,
            next: None
            })
        } else {
            self.head = Some(Node{
            value: value,
            next: Some(Box::new(
            self.head.take().unwrap()
            ))
            })
        }
    }

    pub fn pop(&mut self) {
        self.head = self.head.take().unwrap().next.map(|node| *node)
    }

    pub fn len(&self) -> usize {
        println!("{:?}", self.head);
        let mut ok = self.head.as_ref();
        let mut num = 0;
        while let Some(k) = ok {
             println!("{:?}", ok);
             ok = k.next.as_ref().map(|v| &**v);
             num += 1
        }


        num
    }
}
