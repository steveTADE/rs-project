use std::thread;
use std::time::Duration;
use notify_rust::Notification;
fn main() {
    println!("Hello, world!");
    Notification::new()
    .summary("Firefox News")
    .body("This will almost look like a real firefox notification.")
    .icon("placeholder")
    .timeout(Duration::from_millis(6000)) //milliseconds
    .show().unwrap();
}
