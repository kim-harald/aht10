// If you have aht10.rs in src, use:
mod aht10;
use aht10::Aht10;
use linux_embedded_hal::I2cdev;


fn main() {
    let mut i2c = I2cdev::new("/dev/i2c-1").unwrap();
    let mut aht10 = Aht10::new(&mut i2c);
    let (humidity, temperature) = match aht10.read() {
        Ok((humidity, temperature)) => (humidity, temperature),
        Err(e) => {
            eprintln!("Error reading AHT10: {}", e);
            return;
        }
    };
    println!("Humidity: {}%, Temperature: {}°C", humidity, temperature);
}
