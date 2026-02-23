use std::str::FromStr;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    pub fn ansi_prefix(&self) -> String {
        format!("\x1b[38;2;{};{};{}m", self.r, self.g, self.b)
    }
}

impl FromStr for Color {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if !value.starts_with('#') || value.len() != 7 {
            return Err(format!("invalid hex color format: {value}"));
        }

        let r = u8::from_str_radix(&value[1..3], 16)
            .map_err(|_| format!("invalid red component in color: {value}"))?;
        let g = u8::from_str_radix(&value[3..5], 16)
            .map_err(|_| format!("invalid green component in color: {value}"))?;
        let b = u8::from_str_radix(&value[5..7], 16)
            .map_err(|_| format!("invalid blue component in color: {value}"))?;

        Ok(Self { r, g, b })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColorRule {
    pub target: String,
    pub color: Color,
    pub flags: Vec<char>,
}
