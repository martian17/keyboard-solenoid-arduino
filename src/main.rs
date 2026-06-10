use device_query::{DeviceQuery, DeviceState, Keycode};
use std::time::Duration;
use std::thread;

fn main() {
    // CHANGE THIS to your Arduino's serial port
    let port_name = "/dev/ttyACM0"; 
    let baud_rate = 115200;

    let mut port = serialport::new(port_name, baud_rate)
        .timeout(Duration::from_millis(10))
        .open()
        .expect("Failed to open serial port");

    let device_state = DeviceState::new();
    let mut k_was_pressed = false;

    println!("Listening for 'K' key. Arduino on {}.", port_name);

    loop {
        let keys: Vec<Keycode> = device_state.get_keys();

        let k_is_pressed = keys.contains(&Keycode::Up);

        if k_is_pressed && !k_was_pressed {
            println!("K");
            port.write_all(b"1").unwrap();
            println!("'K' Pressed -> Pin 6 HIGH");
            k_was_pressed = true;
        } else if !k_is_pressed && k_was_pressed {
            println!("N");
            port.write_all(b"0").unwrap();
            println!("'K' Released -> Pin 6 LOW");
            k_was_pressed = false;
        }

        // 10ms delay to prevent maxing out the CPU
        thread::sleep(Duration::from_millis(0));
    }
}
