use crate::{clock::Clock, Mono, Monotonic};

use ds323x::Ds323x;
use hal::gpio::{Gpioc, Resistor};
use hal::{
    gpio::{Edge, Gpioa, Input, Pin, U},
    i2c::I2c,
    prelude::*,
    spi::Spi,
};
use max7219::MAX7219;

pub fn init(
    cp: cortex_m::Peripherals,
    dp: hal::pac::Peripherals,
) -> (Clock, Pin<Gpioa, U<0>, Input>, Pin<Gpioc, U<4>, Input>) {
    Mono::start(cp.SYST, 64_000_000);

    let mut flash = dp.FLASH.constrain();
    let mut rcc = dp.RCC.constrain();
    let mut syscfg = dp.SYSCFG.constrain(&mut rcc.apb2);
    let mut exti = dp.EXTI;

    let mut gpioa = dp.GPIOA.split(&mut rcc.ahb);
    let mut gpiob = dp.GPIOB.split(&mut rcc.ahb);
    let mut gpioc = dp.GPIOC.split(&mut rcc.ahb);

    let clocks = rcc
        .cfgr
        .sysclk(64.MHz())
        .pclk1(32.MHz())
        .pclk2(32.MHz())
        .freeze(&mut flash.acr);

    //  /$$$$$$$  /$$   /$$ /$$$$$$$$ /$$$$$$$$ /$$$$$$  /$$   /$$  /$$$$$$
    // | $$__  $$| $$  | $$|__  $$__/|__  $$__//$$__  $$| $$$ | $$ /$$__  $$
    // | $$  \ $$| $$  | $$   | $$      | $$  | $$  \ $$| $$$$| $$| $$  \__/
    // | $$$$$$$ | $$  | $$   | $$      | $$  | $$  | $$| $$ $$ $$|  $$$$$$
    // | $$__  $$| $$  | $$   | $$      | $$  | $$  | $$| $$  $$$$ \____  $$
    // | $$  \ $$| $$  | $$   | $$      | $$  | $$  | $$| $$\  $$$ /$$  \ $$
    // | $$$$$$$/|  $$$$$$/   | $$      | $$  |  $$$$$$/| $$ \  $$|  $$$$$$/
    // |_______/  \______/    |__/      |__/   \______/ |__/  \__/ \______/

    // https://github.com/stm32-rs/stm32f3xx-hal/blob/master/examples/gpio_interrupts.rs
    //
    // wordclock-r1 pins: hour/− PA0, minute/+ PC4, SET PC5. Each has a 10 kΩ external pull-up
    // and 100 nF to ground on the board; the internal pull-up also keeps a bare breadboard working.

    let mut hour_button = gpioa
        .pa0
        .into_pull_up_input(&mut gpioa.moder, &mut gpioa.pupdr);
    syscfg.select_exti_interrupt_source(&hour_button);
    hour_button.trigger_on_edge(&mut exti, Edge::Falling);
    hour_button.enable_interrupt(&mut exti);

    let mut minute_button = gpioc
        .pc4
        .into_pull_up_input(&mut gpioc.moder, &mut gpioc.pupdr);
    syscfg.select_exti_interrupt_source(&minute_button);
    minute_button.trigger_on_edge(&mut exti, Edge::Falling);
    minute_button.enable_interrupt(&mut exti);

    // SET (PC5): configured so it reads correctly; nothing uses it until the settings menu exists.
    let _set_button = gpioc
        .pc5
        .into_pull_up_input(&mut gpioc.moder, &mut gpioc.pupdr);

    //  /$$       /$$$$$$$$ /$$$$$$$   /$$$$$$
    // | $$      | $$_____/| $$__  $$ /$$__  $$
    // | $$      | $$      | $$  \ $$| $$  \__/
    // | $$      | $$$$$   | $$  | $$|  $$$$$$
    // | $$      | $$__/   | $$  | $$ \____  $$
    // | $$      | $$      | $$  | $$ /$$  \ $$
    // | $$$$$$$$| $$$$$$$$| $$$$$$$/|  $$$$$$/
    // |________/|________/|_______/  \______/

    // Minute dots (wordclock-r1): +1 top-left PA5, +2 top-right PA1, +3 bottom-right PA2,
    // +4 bottom-left PA3. Each drives an N-MOSFET gate (high = dot on); these are the TIM2
    // CH1–CH4 pins, so the dots can be dimmed with PWM later. Status LED (back of the board): PA4.
    let mut dot1 = gpioa
        .pa5
        .into_push_pull_output(&mut gpioa.moder, &mut gpioa.otyper);
    let mut dot2 = gpioa
        .pa1
        .into_push_pull_output(&mut gpioa.moder, &mut gpioa.otyper);
    let mut dot3 = gpioa
        .pa2
        .into_push_pull_output(&mut gpioa.moder, &mut gpioa.otyper);
    let mut dot4 = gpioa
        .pa3
        .into_push_pull_output(&mut gpioa.moder, &mut gpioa.otyper);
    let mut status_led = gpioa
        .pa4
        .into_push_pull_output(&mut gpioa.moder, &mut gpioa.otyper);
    let _ = dot1.set_low();
    let _ = dot2.set_low();
    let _ = dot3.set_low();
    let _ = dot4.set_low();
    let _ = status_led.set_low();

    //  /$$$$$$  /$$$$$$   /$$$$$$
    // |_  $$_/ /$$__  $$ /$$__  $$
    //   | $$  |__/  \ $$| $$  \__/
    //   | $$    /$$$$$$/| $$
    //   | $$   /$$____/ | $$
    //   | $$  | $$      | $$    $$
    //  /$$$$$$| $$$$$$$$|  $$$$$$/
    // |______/|________/ \______/
    //
    // DS3231
    // Default time is 01/01/00T00:00:00
    // https://github.com/eldruin/driver-examples/blob/master/stm32f3-discovery/examples/ds3231-f3.rs

    // wordclock-r1: SCL on PB8, SDA on PB7 (both AF4). The board has 4.7 kΩ pull-ups.
    let mut scl =
        gpiob
            .pb8
            .into_af_open_drain(&mut gpiob.moder, &mut gpiob.otyper, &mut gpiob.afrh);
    let mut sda =
        gpiob
            .pb7
            .into_af_open_drain(&mut gpiob.moder, &mut gpiob.otyper, &mut gpiob.afrl);

    scl.internal_pull_up(&mut gpiob.pupdr, true);
    sda.internal_pull_up(&mut gpiob.pupdr, true);

    let i2c = I2c::new(dp.I2C1, (scl, sda), 100_000.Hz(), clocks, &mut rcc.apb1);
    let clock = Ds323x::new_ds3231(i2c);

    //   /$$$$$$  /$$$$$$$  /$$$$$$
    //  /$$__  $$| $$__  $$|_  $$_/
    // | $$  \__/| $$  \ $$  | $$
    // |  $$$$$$ | $$$$$$$/  | $$
    //  \____  $$| $$____/   | $$
    //  /$$  \ $$| $$        | $$
    // |  $$$$$$/| $$       /$$$$$$
    //  \______/ |__/      |______/
    //
    // https://github.com/stm32-rs/stm32f3xx-hal/blob/master/examples/spi.rs
    // https://github.com/almindor/max7219-examples/blob/master/examples/display_spi.rs
    // https://github.com/almindor/max7219

    let cs = gpiob
        .pb12
        .into_push_pull_output(&mut gpiob.moder, &mut gpiob.otyper);
    let sck = gpiob
        .pb13
        .into_af_push_pull(&mut gpiob.moder, &mut gpiob.otyper, &mut gpiob.afrh);
    // The HAL's SPI needs a MISO pin, but nothing is read back: on wordclock-r1 PB14 is
    // unconnected, so pull it down rather than leave the input floating.
    let mut miso = gpiob
        .pb14
        .into_af_push_pull(&mut gpiob.moder, &mut gpiob.otyper, &mut gpiob.afrh);
    miso.set_internal_resistor(&mut gpiob.pupdr, Resistor::PullDown);
    let mosi = gpiob
        .pb15
        .into_af_push_pull(&mut gpiob.moder, &mut gpiob.otyper, &mut gpiob.afrh);

    let spi = Spi::new(dp.SPI2, (sck, miso, mosi), 3.MHz(), clocks, &mut rcc.apb1);

    let displays = 4;
    let mut display = MAX7219::from_spi_cs(displays, spi, cs).unwrap();

    display.power_on().unwrap();
    for a in 0..displays {
        display.clear_display(a).unwrap();
        display.set_intensity(a, 5).unwrap();
    }

    (
        Clock {
            display,
            clock,
            // delay,
            last_frame: [[0; 8]; 4],
        },
        hour_button,
        minute_button,
    )
}
