use esp_idf_hal::peripherals::{self, Peripherals};
use esp_idf_hal::{
    delay::{Ets, FreeRtos}, 
    gpio::*,
    i2c::{I2cConfig, I2cDriver}, io::Error, units::Hertz, 
    // prelude::*
 };

use esp_idf_hal::gpio::{Input, PinDriver};

use esp_idf_hal::delay::Delay;

use mlx90393::MLX90393;
use mlx90393::constants::DeviceAddress;


use anyhow::Result;
use log::*;
use mlx90393::data::{ MeasurementMode};



fn main() -> Result<()> {
    // It is necessary to call this function once. Otherwise, some patches to the runtime
    // implemented by esp-idf-sys might not link properly. See https://github.com/esp-rs/esp-idf-template/issues/71
    esp_idf_svc::sys::link_patches();

    // Bind the log crate to the ESP Logging facilities
    esp_idf_svc::log::EspLogger::initialize_default();

    log::info!("Hello, world!");

    let peripherals = Peripherals::take().unwrap();

    let pins = peripherals.pins;
    let sda = pins.gpio6; // esp32-c3  has pins.gpio0;
    let scl = pins.gpio7; // esp32-c3  haspins.gpio1;
    let i2c = peripherals.i2c0;
    //let config = I2cConfig::default();
    let config = I2cConfig::new().baudrate(Hertz(100_000).into())
                        .scl_enable_pullup(true)
                        .sda_enable_pullup(true);
    let i2c_dev = I2cDriver::new(i2c, sda, scl, &config).unwrap();

    let mut led_pin23 = PinDriver::output(pins.gpio23).unwrap();
    led_pin23.set_high().unwrap();
    FreeRtos::delay_ms(5000);
    led_pin23.toggle().unwrap();

    
    // create device
    info!("setting up MLX90393");        
    let delay: Delay = Default::default();

    /* ****************  Rpi input pin example

    use rppal::gpio::{Gpio, InputPin};

    // Create an optional input pin (e.g., pin 23), or None if not used
    let pin_opt: Option<InputPin> = Some(gpio.get(23)?.into_input());
    
    // Example of an empty/none pin configuration
    let empty_pin_opt: Option<InputPin> = None;

    */

    let mut _drdy_pin = Some(PinDriver::input(pins.gpio18, Pull::Floating).unwrap() );

    let no_input: Option<PinDriver<'_, Input>> = None;
    
    let mut mlx90393 = MLX90393::new(i2c_dev, DeviceAddress::A1_0_A0_0, delay, 
                            true, true, true, true, no_input);
    mlx90393.init_device().unwrap();

    info!(" mlx90393 data ready delay is calculated, no external pin used here");

    // do a single read data at after power on
    let scaled_measurements = mlx90393.read_data_by_txyz_props(MeasurementMode::Single).unwrap();
    info!(" scaled_measurements = {:#?}", scaled_measurements);
    

    loop {
        FreeRtos::delay_ms(500);
        led_pin23.toggle().unwrap();
        let value = mlx90393.read_data_by_txyz_props(MeasurementMode::Single).unwrap();
        info!("  read values = {:#?}", value);
    }

    Ok(())

}