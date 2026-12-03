use serde::Deserialize;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LayoutMode {
    #[default]
    Auto,
    Full,
    Mini,
}

impl LayoutMode {
    pub const ALL: [LayoutMode; 3] = [LayoutMode::Auto, LayoutMode::Full, LayoutMode::Mini];

    pub fn from_name(name: &str) -> Option<LayoutMode> {
        Self::ALL
            .iter()
            .copied()
            .find(|mode| mode.name().eq_ignore_ascii_case(name))
    }

    pub fn name(self) -> &'static str {
        match self {
            LayoutMode::Auto => "auto",
            LayoutMode::Full => "full",
            LayoutMode::Mini => "mini",
        }
    }

    pub fn next(self) -> LayoutMode {
        let index = Self::ALL.iter().position(|m| *m == self).unwrap_or(0);
        Self::ALL[(index + 1) % Self::ALL.len()]
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Faceplate {
    #[default]
    Lcd,
    Classic,
    Slim,
    Stage,
    Digits,
    Cassette,
    Cover,
}

impl Faceplate {
    pub const ALL: [Faceplate; 7] = [
        Faceplate::Lcd,
        Faceplate::Classic,
        Faceplate::Slim,
        Faceplate::Stage,
        Faceplate::Digits,
        Faceplate::Cassette,
        Faceplate::Cover,
    ];

    pub fn from_name(name: &str) -> Option<Faceplate> {
        Self::ALL
            .iter()
            .copied()
            .find(|plate| plate.name().eq_ignore_ascii_case(name))
    }

    pub fn name(self) -> &'static str {
        match self {
            Faceplate::Lcd => "lcd",
            Faceplate::Classic => "classic",
            Faceplate::Slim => "slim",
            Faceplate::Stage => "stage",
            Faceplate::Digits => "digits",
            Faceplate::Cassette => "cassette",
            Faceplate::Cover => "cover",
        }
    }

    pub fn next(self) -> Faceplate {
        let index = Self::ALL.iter().position(|p| *p == self).unwrap_or(0);
        Self::ALL[(index + 1) % Self::ALL.len()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modes_and_faceplates_cycle_and_parse_by_name() {
        assert_eq!(LayoutMode::Auto.next(), LayoutMode::Full);
        assert_eq!(LayoutMode::Mini.next(), LayoutMode::Auto);
        assert_eq!(LayoutMode::from_name("MINI"), Some(LayoutMode::Mini));
        assert_eq!(LayoutMode::from_name("tiny"), None);
        assert_eq!(Faceplate::Lcd.next(), Faceplate::Classic);
        assert_eq!(Faceplate::Classic.next(), Faceplate::Slim);
        assert_eq!(Faceplate::Digits.next(), Faceplate::Cassette);
        assert_eq!(Faceplate::Cover.next(), Faceplate::Lcd);
        assert_eq!(Faceplate::from_name("STAGE"), Some(Faceplate::Stage));
        assert_eq!(Faceplate::from_name("Classic"), Some(Faceplate::Classic));
    }
}
