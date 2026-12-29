mod alishan;
mod maokong;
mod taipei;

use super::Country;

pub const TAIWAN: Country = Country {
    utc_hours: 8,
    flag: "🇹🇼",
    name: "Taiwan",
    greetings: [
        ("早安", "Good morning"),
        ("你好", "Hello"),
        ("晚上好", "Good evening"),
        ("晚安", "Good night"),
    ],
    scenes: &[taipei::TAIPEI, maokong::MAOKONG, alishan::ALISHAN],
};
