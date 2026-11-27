// Not Full Verison
use chrono::{DateTime, Local};
use std::env;
use std::fs;
use std::fs::OpenOptions;
use std::io::Write;
#[derive(Debug)]
struct Cli {
    food_name: String,
    mass_grams: String,
    calories: f32,
}

fn main() {
    let local_time: DateTime<Local> = Local::now();

    let f_name: Vec<String> = env::args().collect();
    //formating time into only years,month and days.
    let year_month_day = local_time.format("%y-%m-%d");
    let hours_minutes = local_time.format("%H:%M");
    let file_path =
        format!("/home/luka/Documents/CalorieIntake/calorie_intake{year_month_day}.txt");

    let food_calories: f32 = 1.0;
    let input_info = Cli {
        food_name: f_name[1].clone(),
        mass_grams: f_name[2].clone(),
        calories: food_calories,
    };

    let food_calories = OpenOptions::new()
        .read(true)
        .append(true)
        .create(true)
        .open(file_path);

    let calories_file_path = "/home/luka/Documents/CalorieIntake/.food_calories.txt";
    let calories_file = OpenOptions::new().read(true).open(calories_file_path);
    let matching = fs::read_to_string(calories_file_path);

    let c_f_p_c = match matching {
        Ok(ref content) => content.as_str(),
        _ => &String::from("Can't find"),
    };

    let mut line_content: &str = "";

    for line in c_f_p_c.lines() {
        let line = line.trim();
        line_content = line;
    }
    let mut returned_value: (&str, &str) = ("", "");
    for (word, num) in line_content.split_once(char::is_whitespace) {
        let word = word.trim();
        let num = num.trim();
        returned_value.0 = word;
        returned_value.1 = num;
    }
    println!("{:?}", returned_value);

    //let food_calories: f32 = 1.0;

    //let input_info = Cli {
    //  food_name: f_name[1].clone(),
    // mass_grams: f_name[2].clone(),
    // calories: food_calories,
    // };

    //println!("{:?}", input_info);

    let file_path =
        format!("/home/luka/Documents/CalorieIntake/calorie_intake{year_month_day}.txt");

    //   let food_calories = OpenOptions::new()
    //     .read(true)
    //   .append(true)
    // .create(true)
    //.open(file_path);

    // Content of calorie_intake file, one that stores how much calories you took

    let calorie_per_grams = returned_value
        .1
        .parse::<f32>()
        .expect("Can't parse returned Value")
        * input_info
            .mass_grams
            .parse::<f32>()
            .expect("Can't parse mass into f32 ")
        / 100.0;
    //  println!("{:?}", file_content);
    writeln!(
        &food_calories.unwrap(),
        "Calories - {:?} \n Mass - {:?} \n Name - {:?} \n Date - {:?}",
        calorie_per_grams,
        input_info.mass_grams.parse::<f32>().unwrap(),
        input_info.food_name.trim(),
        hours_minutes.to_string(),
    )
    .expect("can't write");

    let file_content = fs::read_to_string(&file_path);
    for line in &file_content {
        println!("{}", line);
    }
    sum_calories(&file_path);

    //   println!("{:?}", year_month_day.to_string());
}

fn sum_calories(path: &String) -> f32 {
    let mut sum: f64 = 1.0;
    let mut line_content = "";
    let file = fs::read_to_string(path).expect("can;t read as string");
    for line in file.lines() {
        let line = line.trim();
        line_content = line;
    }

    for (word, num) in line_content.split_once('-') {
        loop {
            match word.trim() {
                "Calories" => {
                    let mut word = word;
                    let mut num = num;
                    println!("{:?} {:?}", num, word);
                    break;
                }

                _ => continue,
            }
        }
    }

    println!("Sum Of Calories {}", sum);

    1.0
}
