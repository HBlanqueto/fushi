use std::path::PathBuf;

use crate::localize::tr;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaceKind {
    Applications,
    Desktop,
    Documents,
    Downloads,
    Movies,
    Music,
    Pictures,
    Home,
    Computer,
    Trash,
}

impl PlaceKind {
    pub fn title(self) -> &'static str {
        match self {
            Self::Applications => tr!("applications"),
            Self::Desktop => tr!("desktop"),
            Self::Documents => tr!("documents"),
            Self::Downloads => tr!("downloads"),
            Self::Movies => tr!("movies"),
            Self::Music => tr!("music"),
            Self::Pictures => tr!("pictures"),
            Self::Home => tr!("home"),
            Self::Computer => tr!("computer"),
            Self::Trash => tr!("trash"),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub kind: PlaceKind,
    pub path: PathBuf,
}
