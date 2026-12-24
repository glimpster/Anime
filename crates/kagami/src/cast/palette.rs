use genga::math::{V3, rgb};

/// Two-tone colours for each material, already tinted by the light of the scene.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub skin: Tone,
    pub skin_deep: V3,
    pub lip: V3,
    pub hair: Tone,
    pub hair_light: V3,
    pub shirt: Tone,
    pub shirt_deep: V3,
    pub suit: Tone,
    pub suit_light: V3,
    pub coat: Tone,
    pub coat_light: V3,
    pub tie: Tone,
    pub eye_white: Tone,
    pub iris: Tone,
    pub glint: V3,
    pub skin_line: V3,
    pub line: V3,
}

#[derive(Clone, Copy, Debug)]
pub struct Tone {
    pub lit: V3,
    pub shade: V3,
}

impl Palette {
    /// `lit` is the colour of the light, `shade` the colour of the light that reaches the shadows.
    pub fn under(lit: V3, shade: V3) -> Palette {
        let tone = |color: u32| Tone { lit: rgb(color) * lit, shade: rgb(color) * shade };
        Palette {
            skin: tone(0xf3d9c6),
            skin_deep: rgb(0xd9ad98) * shade * 0.72,
            lip: rgb(0xc98f80) * shade.lerp(lit, 0.4),
            hair: Tone { lit: rgb(0x22242e) * lit, shade: rgb(0x12131a) * shade },
            hair_light: rgb(0x5a6580) * lit,
            shirt: tone(0xf4f5f8),
            shirt_deep: rgb(0xc3c8d8) * shade * 0.8,
            suit: tone(0x4a4d58),
            suit_light: rgb(0x656a78) * lit,
            coat: tone(0x2b2d36),
            coat_light: rgb(0x454955) * lit,
            tie: tone(0x23252f),
            eye_white: Tone { lit: rgb(0xeef0f4) * lit, shade: rgb(0xb4bccb) * shade },
            iris: Tone { lit: rgb(0x4b4038) * lit, shade: rgb(0x1a1517) * shade },
            glint: V3::splat(0.95) * lit,
            skin_line: rgb(0x3a2024),
            line: rgb(0x0c0d14),
        }
    }

    pub fn neutral() -> Palette {
        Palette::under(V3::splat(1.0), rgb(0x9aa2c4))
    }
}
