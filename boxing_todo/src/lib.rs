mod err;

pub use err::{ParseErr, ReadErr};

use std::error::Error;
use std::fs::*;
// use std::io::Read;


#[derive(Debug, Eq, PartialEq)]
pub struct Task {
    pub id: u32,
    pub description: String,
    pub level: u32,
}

#[derive(Debug, Eq, PartialEq)]
pub struct TodoList {
    pub title: String,
    pub tasks: Vec<Task>,
}

impl TodoList {
    pub fn get_todo(path: &str) -> Result<TodoList, Box<dyn Error>> {
// let mut file= File::open(path).unwrap();
let contents = read_to_string(path).unwrap_or("is_error".to_string());
let err2 = read_to_string(path).err();

let err = json::parse(&contents).err();
if contents == "is_error" {
     return Err(Box::new(ReadErr {
        child_err: Box::new(err2.unwrap())
     }));
}
// print!(".....{:?}", err);
if err != None {
    return Err(Box::new(ParseErr::Malformed(Box::new(err.unwrap()))));
}
// if let Err(e) = err {
//     return Err(Box::new(e));
// }

// print!(".....{:?}", err);

let json_value = json::parse(&contents)?;

//  let name = json_value["title"].to_string();
let title = json_value["title"].as_str().unwrap_or("Unknown").to_string();
let mut tasks: Vec<_> = Vec::new();

    // let age: Vec<Task> = json_value["tasks"];
   for task_json in json_value["tasks"].members() {
            let task = Task {
                id: task_json["id"].as_u32().unwrap_or(0),
                description: task_json["description"].as_str().unwrap_or("Unnamed").to_string(),
                level: task_json["level"].as_u32().unwrap_or(0),
            };

        tasks.push(task);
    }

    if tasks.is_empty() {
        // let box = Box::new()
        // ParseErr::Empty
        // "Failed to parse todo file:".into()
        return  Err(Box::new(ParseErr::Empty));
        // Err()
    }

    let res = TodoList{title: title, tasks: tasks};

    Ok(res)
    // println!("title: {:?}", res);
    // println!("Age: {}", age);
        
    // let reader = BufReader::new(file);

    // Deserialize JSON to Rust struct
    // let person: TodoList = serde_json::from_reader(reader)?;

    // println!("Name: {}, Age: {}", person.name, person.age);


        // println!("{:?}", contents);
        // println!(">>>>{:?}", json_value.store);



        // todo!()
    }
}





        // let mut tasks = Vec::new();
        // if let Some(task_array) = json_value["tasks"].members().next() {
        //     for task_json in json_value["tasks"].members() {
        //         let description = task_json["description"].as_str().unwrap_or("").to_string();
        //         let done = task_json["done"].as_bool().unwrap_or(false);

        //         tasks.push(Task { description, done });
        //     }
        // }

        // Ok(TodoList { title, tasks })



