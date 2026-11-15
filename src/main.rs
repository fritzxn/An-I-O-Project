use std::{env, error::Error, fs, process};
use An_I_O_Project::search;

fn main() {
    let args: Vec<String> = env::args().collect();

    let config = Config::build(&args).unwrap_or_else(|err| {
        println!(" problem parsing arguments: {err}");
        process::exit(1);
    });

    


    if let Err(e) = run(config) {
        println!("application error {e}");
        process::exit(1);
    };//works like unwrap_or_else
    
}

 fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let content = fs::read_to_string(config.file_path)?;


    for line in search(&config.query, &content) {
        println!("{line}");
    }

    Ok(())

} 
struct Config {
    query: String,
    file_path: String,
}

impl Config {
    fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 3 {
            return Err("not enough arguments")
        }

        let query = args[1].clone();
        let file_path = args[2].clone();

        Ok(Config {query, file_path})


    }
}

