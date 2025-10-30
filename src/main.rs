
trait Character {
    fn energy (&self) -> String;
}

#[derive(Debug, Default)]
struct Person {
    name: String,
    age: i32,
    weight: String,
    height: String,
}

impl Person {
    fn new(name: String, age: i32, weight: String, height: String) -> Self{
        Person {
            name,
            age,
            weight,
            height
        }
    }

    fn printperson(&self){
        println!("Person: {}, {}, {}, {}", self.name, self.age, self.weight, self.height);
    }
}


impl Character for Person {
    fn energy (&self) -> String {
        format!("Gigachad {}", self.name)
    }
}


fn main() {

    let person = Person::new("Gustaf Bergqvist".to_string(), 30, "100kg".to_string(), "170cm".to_string());
    let zero_values = Person::default();

    println!("{:?}", zero_values);
    println!("{}", person.energy());

    person.printperson();
    
}
