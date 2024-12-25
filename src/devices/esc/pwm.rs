//
//  BETTERFLIGHT
//  Copyright (C) 2024  Elijah Shvarov
//
//  This program is free software: you can redistribute it and/or modify
//  it under the terms of the GNU General Public License as published by
//  the Free Software Foundation, either version 3 of the License, or
//  (at your option) any later version.
//
//  This program is distributed in the hope that it will be useful,
//  but WITHOUT ANY WARRANTY; without even the implied warranty of
//  MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
//  GNU General Public License for more details.
//
//  You should have received a copy of the GNU General Public License
//  along with this program.  If not, see <http://www.gnu.org/licenses/>.
//

use embassy_stm32::gpio::OutputType;
use embassy_stm32::time::Hertz;
use embassy_stm32::timer::simple_pwm::{PwmPin, SimplePwm};
use embassy_stm32::timer::{CaptureCompare16bitInstance, Channel};
use embassy_stm32::timer::{Channel1Pin, Channel2Pin, Channel3Pin, Channel4Pin, CountingMode};
use embassy_stm32::Peripheral;

use crate::devices::esc::SpeedController;

const FREQENCY: Hertz = embassy_stm32::time::Hertz(490);

// An implementation of the interface to an ESC, which is controlled by a PWM signal
pub struct PwmController<'a, C> {
    // An object used for interfacing with PWM controller
    pwm: SimplePwm<'a, C>,

    // The channel that is active on the timer
    channel: Channel,
}

impl<'a, C> PwmController<'a, C>
where
    C: CaptureCompare16bitInstance,
{
    /// Create a controller that uses channel #1 of the timer
    ///
    /// # Examples
    ///
    /// ```
    /// use devices::esc::pwm::PwmController;
    /// use devices::esc::SpeedController;
    ///
    /// let p = embassy_stm32::init(Default::default());
    /// let mut esc = PwmController::on_ch1(p.TIM1, p.PA8);
    /// ```
    pub fn on_ch1<V>(timer: V, pin: impl Channel1Pin<C>) -> Self
    where
        V: Peripheral<P = C> + 'a,
    {
        let output = PwmPin::new_ch1(pin, OutputType::PushPull);

        // Create the PWM instance for the given channel and start it
        let mut pwm = SimplePwm::new(
            timer,
            Some(output),
            None,
            None,
            None,
            FREQENCY,
            CountingMode::EdgeAlignedUp,
        );
        pwm.enable(Channel::Ch1);

        // Set the minimum throttle to arm the motors
        let mut controller = Self {
            pwm,
            channel: Channel::Ch1,
        };
        controller.set_throttle(1000);

        controller
    }

    /// Create a controller that uses channel #2 of the timer
    ///
    /// # Examples
    ///
    /// ```
    /// use devices::esc::pwm::PwmController;
    /// use devices::esc::SpeedController;
    ///
    /// let p = embassy_stm32::init(Default::default());
    /// let mut esc = PwmController::on_ch2(p.TIM1, p.PA9);
    /// ```
    pub fn on_ch2<V>(timer: V, pin: impl Channel2Pin<C>) -> Self
    where
        V: Peripheral<P = C> + 'a,
    {
        let output = PwmPin::new_ch2(pin, OutputType::PushPull);

        // Create the PWM instance for the given channel and start it
        let mut pwm = SimplePwm::new(
            timer,
            None,
            Some(output),
            None,
            None,
            FREQENCY,
            CountingMode::EdgeAlignedUp,
        );
        pwm.enable(Channel::Ch2);

        // Set the minimum throttle to arm the motors
        let mut controller = Self {
            pwm,
            channel: Channel::Ch2,
        };
        controller.set_throttle(1000);

        controller
    }

    /// Create a controller that uses channel #3 of the timer
    ///
    /// # Examples
    ///
    /// ```
    /// use devices::esc::pwm::PwmController;
    /// use devices::esc::SpeedController;
    ///
    /// let p = embassy_stm32::init(Default::default());
    /// let mut esc = PwmController::on_ch3(p.TIM1, p.PA10);
    /// ```
    pub fn on_ch3<V>(timer: V, pin: impl Channel3Pin<C>) -> Self
    where
        V: Peripheral<P = C> + 'a,
    {
        let output = PwmPin::new_ch3(pin, OutputType::PushPull);

        // Create the PWM instance for the given channel and start it
        let mut pwm = SimplePwm::new(
            timer,
            None,
            None,
            Some(output),
            None,
            FREQENCY,
            CountingMode::EdgeAlignedUp,
        );
        pwm.enable(Channel::Ch3);

        // Set the minimum throttle to arm the motors
        let mut controller = Self {
            pwm,
            channel: Channel::Ch3,
        };
        controller.set_throttle(1000);

        controller
    }

    /// Create a controller that uses channel #4 of the timer
    ///
    /// # Examples
    ///
    /// ```
    /// use devices::esc::pwm::PwmController;
    /// use devices::esc::SpeedController;
    ///
    /// let p = embassy_stm32::init(Default::default());
    /// let mut esc = PwmController::on_ch4(p.TIM1, p.PA11);
    /// ```
    pub fn on_ch4<V>(timer: V, pin: impl Channel4Pin<C>) -> Self
    where
        V: Peripheral<P = C> + 'a,
    {
        let output = PwmPin::new_ch4(pin, OutputType::PushPull);

        // Create the PWM instance for the given channel and start it
        let mut pwm = SimplePwm::new(
            timer,
            None,
            None,
            None,
            Some(output),
            FREQENCY,
            CountingMode::EdgeAlignedUp,
        );
        pwm.enable(Channel::Ch4);

        // Set the minimum throttle to arm the motors
        let mut controller = Self {
            pwm,
            channel: Channel::Ch4,
        };
        controller.set_throttle(1000);

        controller
    }
}

impl<'a, C> SpeedController for PwmController<'a, C>
where
    C: CaptureCompare16bitInstance,
{
    type Duty = <SimplePwm<'a, C> as embedded_hal::Pwm>::Duty;

    /// Sets the throttle of the connected motor
    ///
    /// # Examples
    ///
    /// ```
    /// use devices::esc::pwm::PwmController;
    /// use devices::esc::SpeedController;
    ///
    /// let p = embassy_stm32::init(Default::default());
    /// let mut esc = PwmController::on_ch1(p.TIM1, p.PA8);
    /// esc.set_throttle(1500);
    /// ```
    fn set_throttle(&mut self, value: Self::Duty) {
        self.pwm.set_duty(self.channel, value);
    }
}
