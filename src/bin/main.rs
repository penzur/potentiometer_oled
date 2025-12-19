#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]
#![deny(clippy::large_stack_frames)]

use core::fmt::Write;

use defmt::info;
use embedded_graphics::mono_font::MonoTextStyle;
use embedded_graphics::mono_font::iso_8859_16::FONT_9X18_BOLD;
use embedded_graphics::pixelcolor::BinaryColor;
use embedded_graphics::prelude::*;
use embedded_graphics::text::Text;
use esp_hal::analog::adc::{Adc, AdcConfig, Attenuation};
use esp_hal::clock::CpuClock;
use esp_hal::delay::Delay;
use esp_hal::{i2c, main};
use esp_println as _;
use heapless::String;
use ssd1306::mode::DisplayConfig;
use ssd1306::size::DisplaySize128x64;
use ssd1306::{I2CDisplayInterface, Ssd1306, prelude};

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

// This creates a default app-descriptor required by the esp-idf bootloader.
// For more information see: <https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/system/app_image_format.html#application-description>
esp_bootloader_esp_idf::esp_app_desc!();

#[allow(
    clippy::large_stack_frames,
    reason = "it's not unusual to allocate larger buffers etc. in main"
)]
#[main]
fn main() -> ! {
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    let i2c0 = peripherals.I2C0;
    let sda = peripherals.GPIO21;
    let scl = peripherals.GPIO22;

    let config = i2c::master::Config::default();
    let i2c_driver = i2c::master::I2c::new(i2c0, config)
        .unwrap()
        .with_sda(sda)
        .with_scl(scl);
    let i2cd_interface = I2CDisplayInterface::new(i2c_driver);
    let mut display = Ssd1306::new(
        i2cd_interface,
        DisplaySize128x64,
        prelude::DisplayRotation::Rotate0,
    )
    .into_buffered_graphics_mode();

    display.init().unwrap();
    display.flush().unwrap();
    let style = MonoTextStyle::new(&FONT_9X18_BOLD, BinaryColor::On);

    let mut adc1_config = AdcConfig::new();
    let mut pot = adc1_config.enable_pin(analog_pin, Attenuation::_11dB);
    let mut adc1 = Adc::new(peripherals.ADC2, adc1_config);

    let delay = Delay::new();
    let mut previous_val: u8 = 0;

    loop {
        display.clear(BinaryColor::Off).unwrap();

        let pot_val: u16 = nb::block!(adc1.read_oneshot(&mut pot)).unwrap_or(0);
        let percent_val: u8 = ((pot_val as u32 * 100) / 4095) as u8;
        if percent_val != previous_val {
            info!("value: {}", percent_val);
            previous_val = percent_val;
        }

        let mut buf: String<32> = String::new();
        write!(buf, "value: {}", percent_val).unwrap();

        Text::new(buf.as_str(), Point::new(10, 32), style)
            .draw(&mut display)
            .unwrap();
        display.flush().unwrap();

        delay.delay_millis(100);
    }
}
