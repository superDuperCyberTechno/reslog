use chrono::{DateTime, Local};
use std::env::{args, home_dir};
use std::fs::File;
use std::io::{BufRead, BufReader, Seek, SeekFrom, Write};
use std::path::Path;
use std::time::SystemTime;
use sysinfo::System;
use std::process::exit;

fn main() {
    let home_dir = home_dir().unwrap();
    let home_dir = home_dir.to_str().unwrap();
    let reslog_file_path = format!("{}{}", home_dir, "/reslog.csv");
    let reslog_file_path = Path::new(&reslog_file_path);

    let args: Vec<String> = args().collect();

    if args.len() > 1 {
        let cmd = &args[1];

        //passing "init" as the first argument will create (and truncate) the CSV log file, writing a header
        if cmd == "init" {
            let csv_header = String::from("timestamp,memory_used_percent,cpu_used_percent");
            let mut reslog_file = File::create(&reslog_file_path).expect("Cannot create ~/reslog.csv");
            writeln!(reslog_file, "{}", csv_header).expect("Cannot write to ~/reslog.csv");
            exit(0)
        }
    }

    //timestamp, system timezone, RFC3339-formatted
    let now = SystemTime::now();
    let now: DateTime<Local> = now.into();
    let timestamp = now.to_rfc3339();

    //collect current system statistics
    let sys = System::new_all();
    //memory in gigabytes, 1 trillion bytes
    let mem_total = sys.total_memory() as f32 / 1000000000f32;
    let mem_used = sys.used_memory() as f32 / 1000000000f32;
    let mem_used_percent = (mem_used / mem_total) * 100.0;
    //we round the numbers because we really don't care about anything more precise than integer percent
    let mem_used_percent = mem_used_percent.round() as i8;
    let cpu_use_percent = sys.global_cpu_usage().round() as i8;

    //format the current statistics string, we need this for checking if we already logged these stats
    let csv_statistics_string = format!("{},{}", mem_used_percent, cpu_use_percent);
    //format the whole csv row
    let csv_string_row = format!("{},{}", timestamp, &csv_statistics_string);

    //open the file in append mode, with reading
    let mut reslog_file = File::options()
        .append(true)
        .read(true)
        .create(true)
        .open(&reslog_file_path)
        .expect("Cannot write to ~/reslog.csv");

    let reslog_file_size = reslog_file.metadata().unwrap().len() as u64;
    //this is not very precise, but it will do, we only want to look at the last 2 column values
    let csv_last_line_byte_offset = reslog_file_size - csv_string_row.len() as u64;
    let _ = reslog_file.seek(SeekFrom::Start(csv_last_line_byte_offset - 1));

    let mut bufread = BufReader::new(&reslog_file);
    let mut last_line = String::new();
    let _ = bufread.read_line(&mut last_line);

    //if the last line does not contain our current statistics, write them to the file
    if !last_line.contains(csv_statistics_string.as_str()) {
        writeln!(reslog_file, "{}", csv_string_row).expect("Cannot write to ~/reslog.csv");
    }
}
