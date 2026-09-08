#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]
#![deny(clippy::large_stack_frames)]

use embassy_executor::Spawner;
use embassy_time::{Duration, Timer};
use esp_hal::clock::CpuClock;
use esp_hal::timer::timg::TimerGroup;
use log::{error, info};



use esp_hal::{
    gpio::{Input, InputConfig, Io, Level, Output, OutputConfig, Pull},
    i2c::master::{Config, I2c},
    time::Rate,
};


use mlx90393::MLX90393;
use mlx90393::constants::DeviceAddress;
use mlx90393::data::MeasurementMode;

#[panic_handler]
fn panic(panic_info: &core::panic::PanicInfo) -> ! {
    error!("{}", panic_info);
    loop {}
}

extern crate alloc;

// This creates a default app-descriptor required by the esp-idf bootloader.
// For more information see: <https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/system/app_image_format.html#application-description>
esp_bootloader_esp_idf::esp_app_desc!();

#[allow(
    clippy::large_stack_frames,
    reason = "it's not unusual to allocate larger buffers etc. in main"
)]
#[esp_rtos::main]
async fn main(spawner: Spawner) -> ! {
    // generator version: 1.3.0
    // generator parameters: --chip esp32c6 -o esp32c6-mini-1 -o alloc -o unstable-hal -o embassy -o log -o vscode -o stable-x86_64-unknown-linux-gnu

    esp_println::logger::init_logger_from_env();

    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);


    // OJS


    let mut led = Output::new(peripherals.GPIO23, Level::Low, OutputConfig::default());

    let sda_pin = peripherals.GPIO6;
    let scl_pin = peripherals.GPIO7;

    let i2c_config = Config::default().with_frequency(Rate::from_khz(100));

    let mut i2c_dev = I2c::new(peripherals.I2C0, i2c_config)
        .unwrap()
        .with_sda(sda_pin)
        .with_scl(scl_pin)
        .into_async();

    //let input_config = InputConfig::default().with_pull(Pull::Up);

    let mut input_config = InputConfig::default();
    input_config.with_pull(Pull::Down);

    let drdy_pin = Input::new(peripherals.GPIO18, input_config);

    // let drdy_pin_option = Some(drdy_pin); // wire MLX90393 INT pin to ESP32-C6 mini GPIO18

    
     let _no_input:Option<Input<'_>> = None; // or if using delay instead of INT pin

    let mut mlx90393 = MLX90393::new(i2c_dev, DeviceAddress::A1_0_A0_0, embassy_time::Delay, 
                            true, true, true, false,  Some(drdy_pin));




    // The following pins are used to bootstrap the chip. They are available
    // for use, but check the datasheet of the module for more information on them.
    // - GPIO4
    // - GPIO5
    // - GPIO8
    // - GPIO9
    // - GPIO15
    // These GPIO pins are in use by some feature of the module and should not be used.
    let _ = peripherals.GPIO24;
    let _ = peripherals.GPIO25;
    let _ = peripherals.GPIO26;
    let _ = peripherals.GPIO27;
    let _ = peripherals.GPIO28;
    let _ = peripherals.GPIO29;
    let _ = peripherals.GPIO30;

    esp_alloc::heap_allocator!(#[esp_hal::ram(reclaimed)] size: 65536);

    let timg0 = TimerGroup::new(peripherals.TIMG0);
    
    // 3. Extract your timer and watchdog handles

    let sw_interrupt =
        esp_hal::interrupt::software::SoftwareInterruptControl::new(peripherals.SW_INTERRUPT);
    esp_rtos::start(timg0.timer0, sw_interrupt.software_interrupt0);

    info!("Embassy initialized!  MLX90393 burst mode example with temperature and x axis readings.");
    led.set_high();

    mlx90393.init_device().await.unwrap();
    info!("mlx90393 init_device() called.");

    // mlx90393.set_trig_int(true).await.unwrap();
    let trig_int = mlx90393.get_trig_int().await.unwrap();
    info!("trig_int is:  {:#}", trig_int);




    mlx90393.start_measurement_mode(MeasurementMode::Single, true, true, false, true).await.unwrap();
    info!("  called start_measurement_mode returned");
     // do a single read_data after power on
    let scaled_measurements = mlx90393.read_data_by_txyz_props(MeasurementMode::Single).await.unwrap();
    info!(" scaled_measurements = {:#?}", scaled_measurements);



    mlx90393.set_burst_data_rate(42).await.unwrap();  // 42 * 20 msec
    let burst_data_rate = mlx90393.get_burst_data_rate().await.unwrap();
    info!("  burst data rate is {:#}", burst_data_rate);  // read it back to make sure it changed


    let trig_int = mlx90393.get_trig_int().await.unwrap();
    info!(" mlx90393 trig_int is {:#}", trig_int);

    mlx90393.start_measurement_mode(MeasurementMode::Burst, true, true, false, true).await.unwrap();

    // let trig_int = mlx90393.get_trig_int().await.unwrap();
    //info!(" mlx90393 trig_int is {:#}", trig_int);

    Timer::after(Duration::from_secs(1)).await;

    // TODO: Spawn some tasks
    let _ = spawner;

    loop {
        Timer::after(Duration::from_millis(10)).await;  // if you sleep longer than burst_data_rate interval
                                                         // unread measurements are overwritten by new ones.
        let measurement = mlx90393.read_data_by_txyz_params(true, true, true, false).await.unwrap();
        info!("  measurement = {:#?}", measurement);
        led.toggle();
        Timer::after(Duration::from_millis(100)).await;  // if you sleep longer than burst_data_rate interval
                                                         // unread measurements are overwritten by new ones.
    }

}
