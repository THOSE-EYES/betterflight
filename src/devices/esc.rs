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

pub mod pwm;

// A trait, used for ESC implementations
pub trait SpeedController {
    type Duty;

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
    fn set_throttle(&mut self, value: Self::Duty);
}

// A trait, used for multi-ESC implementations
pub trait ComboSpeedController {
    type Duty;
    type Channel;

    /// Sets the throttle of the  motor on the specified channel
    ///
    /// # Examples
    ///
    /// ```
    /// use devices::esc::pwm::PwmComboController;
    /// use devices::esc::SpeedController;
    ///
    /// let p = embassy_stm32::init(Default::default());
    /// let mut esc = PwmComboController::new(p.TIM1, p.PA8, p.PA9, p.PA10, p.PA11);
    /// esc.set_throttle_ch(1500, Channel::Ch1);
    /// ```
    fn set_throttle_ch(&mut self, value: Self::Duty, channel: Self::Channel);
}
