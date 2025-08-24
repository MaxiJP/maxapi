use std::{
    fs,
    io::{BufReader, prelude::*},
    net::{TcpListener, TcpStream},
};

fn main() {
    let listener = TcpListener::bind("127.0.0.1:6942").unwrap();

    for stream in listener.incoming() {
        let stream = stream.unwrap();

        handle_connection(stream);
    }
}

fn handle_connection(stream: TcpStream) {
    let buf_reader = BufReader::new(&stream);
    let request_line = buf_reader.lines().next().unwrap().unwrap();

    let wanted_page: Vec<&str> = request_line.split(" ").collect();
    let args: Vec<&str> = wanted_page[1].split("?").collect();

    handle_request(args[0], stream, args);
}

fn handle_request(request_uri: &str, mut stream: TcpStream, args: Vec<&str>) {

    let mut username = "";
    let mut password = "";

    if args.len() >= 2 {
        let args_broken: Vec<&str> = args[1].split("&").collect();
        println!("Args are as follows: {:?}", args_broken);
        for arg in args_broken {
            let temp: Vec<&str> = arg.split("=").collect();
            if temp[0] == "username" {
                username = temp[1];
            } else if temp[0] == "password" {
                password = temp[1];
            } else {
                println!("Unknown argument \"{}\".", temp[0]);
            }
        }
    } else {
        println!("We have no args.");
    }
    
    if request_uri == "/max" {

        let status_line = "HTTP/1.1 200 OK";
        let contents = format!("{{\"username\": \"{}\",\"password\": \"{}\"}}", username, password);
        let length = contents.len();
        let response = format!(
            "{status_line}\r\nContent-Length: {length}\r\nContent-Type: application/json\r\n\r\n{contents}"
        );

        stream.write_all(response.as_bytes()).unwrap();
    } else if request_uri == "/api/echo" {
        let status_line = "HTTP/1.1 200 OK";
        let contents = fs::read_to_string("max.json").unwrap();
        let length = contents.len();
        let response = format!(
            "{status_line}\r\nContent-Length: {length}\r\nContent-Type: application/json\r\n\r\n{contents}"
        );

        stream.write_all(response.as_bytes()).unwrap();
    } else {
        let status_line = "HTTP/1.1 404";
        let contents = fs::read_to_string("404.html").unwrap();
        let length = contents.len();
        let response = format!(
            "{status_line}\r\nContent-Length: {length}\r\n\r\n{contents}"
        );

        stream.write_all(response.as_bytes()).unwrap();
    }
}