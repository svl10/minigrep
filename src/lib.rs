use std::fs;


#[derive(Debug)]
pub struct Config{
    query: String,
    file_path: String
}

impl Config{
    pub fn new(args: &[String]) -> Result<Config, &'static str>{
        if args.len() < 3{
            return Err("Arguments too short")
        }
        let query = args[1].clone();
        let file_path = args[2].clone();

        Ok(Config{ query, file_path })
    }

    pub fn reded(self){
        println!("{}", fs::read_to_string(self.file_path).expect("Dafaq"))
    }
}