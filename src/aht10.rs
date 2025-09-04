use std::thread::sleep;
use embedded_hal::i2c::I2c;

use core::marker::PhantomData;
pub struct Aht10<I2C, E> {
    pub i2c: I2C,
    _error: PhantomData<E>,
}

impl<I2C, E> Aht10<I2C, E>
where
    I2C: I2c<Error = E>,
{
    pub const ADDRESS: u8 = 0x38;
    pub const INIT_COMMAND: [u8; 1] = [0b1110_0001];
    pub const MEASURE_COMMAND: [u8; 1] = [0b1010_1100];
    pub const RESET_COMMAND: [u8; 1] = [0b1011_1010];

    pub fn new(i2c: I2C) -> Self {
        let mut aht10 = Aht10 { i2c, _error: PhantomData };
        let _ = aht10.init();
        aht10
    }

    pub fn init(&mut self) -> Result<(), E> {
        self.i2c.write(Self::ADDRESS, &Self::INIT_COMMAND)?;
        sleep(std::time::Duration::from_millis(40));
        self.reset()?;
        Ok(())
    }

    pub fn reset(&mut self) -> Result<(), E> {
        self.i2c.write(Self::ADDRESS, &Self::RESET_COMMAND)?;
        Ok(())
    }

    pub fn read(&mut self) -> Result<(f32, f32), E> {
        self.i2c.write(Self::ADDRESS, &Self::MEASURE_COMMAND)?;
        let mut buf = [0u8; 6];
        sleep(std::time::Duration::from_millis(75));
        self.i2c.read(Self::ADDRESS, &mut buf)?;

        let humidity_raw =
            ((buf[1] as u32) << 12) | ((buf[2] as u32) << 4) | ((buf[3] as u32) >> 4);
        let temperature_raw =
            (((buf[3] as u32 & 0x0F) << 16) | ((buf[4] as u32) << 8) | (buf[5] as u32)) as i32;

        let humidity = (humidity_raw as f32 * 100.0) / 1048576.0;
        let temperature = ((temperature_raw as f32 * 200.0) / 1048576.0) - 50.0;

        Ok((humidity, temperature))
    }
}
