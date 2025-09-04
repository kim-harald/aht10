use crate::aht10::Aht10;
use core::convert::Infallible;
use embedded_hal::i2c::{ErrorType, I2c, Operation};

#[allow(dead_code)]
struct MockI2c {
    pub written: Vec<(u8, Vec<u8>)>,
    pub to_read: Vec<u8>,
}

impl MockI2c {
    fn new(to_read: Vec<u8>) -> Self {
        Self { written: Vec::new(), to_read }
    }
}

impl ErrorType for MockI2c {
    type Error = Infallible;
}

impl I2c for MockI2c {
    fn write(&mut self, addr: u8, bytes: &[u8]) -> Result<(), Infallible> {
        self.written.push((addr, bytes.to_vec()));
        Ok(())
    }
    fn read(&mut self, _addr: u8, buf: &mut [u8]) -> Result<(), Infallible> {
        for (i, b) in buf.iter_mut().enumerate() {
            *b = *self.to_read.get(i).unwrap_or(&0);
        }
        Ok(())
    }
    fn write_read(&mut self, _addr: u8, _bytes: &[u8], buf: &mut [u8]) -> Result<(), Infallible> {
        for (i, b) in buf.iter_mut().enumerate() {
            *b = *self.to_read.get(i).unwrap_or(&0);
        }
        Ok(())
    }
    fn transaction(&mut self, _addr: u8, _ops: &mut [Operation]) -> Result<(), Infallible> {
        Ok(())
    }
}

#[test]
fn test_init_writes_init_and_reset() {
    let mock = MockI2c::new(vec![]);
    let sensor = Aht10::<MockI2c, Infallible>::new(mock);
    // Should have written INIT_COMMAND and RESET_COMMAND
    let written = sensor.i2c.written.clone();
    assert_eq!(written[0].1, Aht10::<MockI2c, Infallible>::INIT_COMMAND);
    assert_eq!(written[1].1, Aht10::<MockI2c, Infallible>::RESET_COMMAND);
}

#[test]
fn test_read_parses_data() {
    // Provide mock data for humidity and temperature
    let mock = MockI2c::new(vec![0, 0x66, 0x66, 0x66, 0x66, 0x66]);
    let mut sensor = Aht10::<MockI2c, Infallible>::new(mock);
    let result = sensor.read();
    assert!(result.is_ok());
    let (humidity, temperature) = result.unwrap();
    // Just check that it returns floats
    assert!(humidity.is_finite());
    assert!(temperature.is_finite());
}
