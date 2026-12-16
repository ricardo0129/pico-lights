pub struct UpdateInfo {
    pub tick: u16,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    pub fn default() -> Self {
        Color { r: 0, g: 0, b: 0 }
    }
}

/// Input a value 0 to 255 to get a color value
/// The colours are a transition r - g - b - back to r.
fn wheel(mut wheel_pos: u8) -> Color {
    wheel_pos = 255 - wheel_pos;
    if wheel_pos < 85 {
        return Color {
            r: 255 - wheel_pos * 3,
            g: 0,
            b: wheel_pos * 3,
        };
    }
    if wheel_pos < 170 {
        wheel_pos -= 85;
        return Color {
            r: 0,
            g: wheel_pos * 3,
            b: 255 - wheel_pos * 3,
        };
    }
    wheel_pos -= 170;
    Color {
        r: wheel_pos * 3,
        g: 255 - wheel_pos * 3,
        b: 0,
    }
}

pub fn color_wheel_transform(colors: &mut Vec<Color>, update_info: &UpdateInfo) {
    colors
        .iter_mut()
        .enumerate()
        .for_each(|(i, color)| *color = wheel(((i as u16 + update_info.tick) % 256) as u8));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_color_wheel_transform() {
        let mut test_colors: Vec<Color> = vec![Color::default()];
        let update_info = UpdateInfo { tick: 0 };
        color_wheel_transform(&mut test_colors, &update_info);
        assert_ne!(test_colors, vec![Color::default()]);
    }
}
