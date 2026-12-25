//! The error for a frame class of `astrobaryon.coordinates` given a position.
//!
//! In `AstroPy` a frame object may hold data, `ICRS(ra=10.0 * u.deg, dec=41.0 * u.deg)`. Here a
//! frame says only which axes are meant, and a `SkyCoord` holds the position, so such a call is
//! an error. Its note writes the `SkyCoord` line with the program's own arguments, ready to
//! copy (roadmap 4.2.18.37). A frame class that comes to hold data replaces this module.

use super::Body;
use super::calls::Arguments;
use database::File;
use syntax::NodeId;
use types::{Type, TypeKind};

/// Where the library's files that define the frame classes begin.
const FRAME_FILES: &str = "<std>/coordinates_";

/// The keywords that give a position, beside the proper motions, which all begin with `pm_`.
const POSITION_KEYWORDS: [&str; 16] = [
    "ra",
    "dec",
    "l",
    "b",
    "lon",
    "lat",
    "sgl",
    "sgb",
    "az",
    "alt",
    "ha",
    "x",
    "y",
    "z",
    "distance",
    "radial_velocity",
];

/// How a `SkyCoord` names a frame it is made in.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Naming {
    /// By its name in small letters, `frame="fk5"`, with its attributes beside it.
    Text,
    /// By the frame itself, `frame=AltAz(obstime=t, location=site)`, for two angles.
    Angles,
    /// By the frame itself, for `x`, `y` and `z` alone.
    Lengths,
    /// Not at all yet: a position reaches the frame through `transform_to`.
    Never,
}

/// How a `SkyCoord` names the frame class `name`, or `None` when it is no frame class.
fn naming(name: &str) -> Option<Naming> {
    match name {
        "ICRS"
        | "FK5"
        | "FK4"
        | "FK4NoETerms"
        | "Galactic"
        | "Supergalactic"
        | "BarycentricMeanEcliptic"
        | "BarycentricTrueEcliptic" => Some(Naming::Text),
        "GCRS" | "CIRS" | "TETE" | "AltAz" | "HADec" | "SkyOffsetFrame" => Some(Naming::Angles),
        "ITRS" | "TEME" | "Galactocentric" => Some(Naming::Lengths),
        "HCRS"
        | "LSR"
        | "LSRK"
        | "LSRD"
        | "PrecessedGeocentric"
        | "GalacticLSR"
        | "HeliocentricEclipticIAU76"
        | "HeliocentricMeanEcliptic"
        | "HeliocentricTrueEcliptic"
        | "GeocentricMeanEcliptic"
        | "GeocentricTrueEcliptic" => Some(Naming::Never),
        _ => None,
    }
}

/// Whether `keyword` gives a part of a position, rather than an attribute of a frame.
fn gives_position(keyword: &str) -> bool {
    keyword.starts_with("pm_") || POSITION_KEYWORDS.contains(&keyword)
}

impl<'db> Body<'db> {
    /// Reports the call `node` of the class `name` of `file`, written as `callee`, when the class
    /// is a frame and `arguments` hold a position; `None` leaves the call to the usual check.
    pub(super) fn frame_given_position(
        &mut self,
        node: NodeId,
        callee: &str,
        (file, name): (File, NodeId),
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let source = file.source(self.db);
        if !source.name().starts_with(FRAME_FILES) {
            return None;
        }
        let tree = self.db.parse(file).tree();
        let class = tree.text(name, source.text());
        let written = naming(class)?;
        let mut keywords = arguments.keywords.iter();
        if !keywords.any(|&(keyword, _)| gives_position(self.tree.text(keyword, self.text)))
            && !self.position_first(arguments)
        {
            return None;
        }
        let hint = self.sky_coord_line(callee, class, written, arguments);
        self.untyped(arguments);
        let message = format!("`{callee}` is a frame, which holds no position of its own");
        let label = "a position given to a frame";
        Some(self.lowerer.error(node, &message, label, Some(&hint)))
    }

    /// Whether the first of `arguments` given by position is an angle or a length. No frame's own
    /// first attribute is one: they are times, texts and positions.
    fn position_first(&mut self, arguments: &Arguments) -> bool {
        if arguments.positional.is_empty() {
            return false;
        }
        let (given, _) = self.given(arguments);
        let Some((None, first)) = given.first() else {
            return false;
        };
        match first.ty.kind(self.db) {
            TypeKind::Quantity { .. } => true,
            TypeKind::Struct(class) => {
                let text = class.file.source(self.db).text();
                let name = self.db.parse(class.file).tree().text(class.name, text);
                matches!(name, "Angle" | "Longitude" | "Latitude")
            }
            _ => false,
        }
    }

    /// The note of the error: the `SkyCoord` that holds the position `arguments` give in the
    /// frame `class`, written as `callee`, or why there is none.
    fn sky_coord_line(
        &self,
        callee: &str,
        class: &str,
        naming: Naming,
        arguments: &Arguments,
    ) -> String {
        let text = |node: NodeId| {
            let written = self.tree.text(node, self.text);
            written.split_whitespace().collect::<Vec<_>>().join(" ")
        };
        let mut position = Vec::new();
        for (index, &argument) in arguments.positional.iter().enumerate() {
            let keyword = match (naming, index) {
                (Naming::Lengths, 0) => "x=",
                (Naming::Lengths, 1) => "y=",
                (Naming::Lengths, 2) => "z=",
                (Naming::Angles, 2) => "distance=",
                _ => "",
            };
            position.push(format!("{keyword}{}", text(argument)));
        }
        let mut attributes = Vec::new();
        let mut lengths = false;
        for &(keyword, value) in &arguments.keywords {
            let keyword = text(keyword);
            lengths |= matches!(keyword.as_str(), "x" | "y" | "z");
            let given = format!("{keyword}={}", text(value));
            if gives_position(&keyword) {
                position.push(given);
            } else {
                attributes.push(given);
            }
        }
        if naming == Naming::Never {
            return format!(
                "a `SkyCoord` holds a position, but cannot be made in `{callee}` yet: make it in \
                 a frame such as ICRS and use `transform_to({callee}(...))`"
            );
        }
        if lengths && naming != Naming::Lengths {
            return format!(
                "a `SkyCoord` holds a position, but takes `x`, `y` and `z` only in `ITRS`, \
                 `TEME` and `Galactocentric`: give it two angles and a `distance` in `{callee}`"
            );
        }
        if naming == Naming::Text {
            position.push(format!("frame=\"{}\"", class.to_lowercase()));
            position.append(&mut attributes);
        } else {
            position.push(format!("frame={callee}({})", attributes.join(", ")));
        }
        let module = callee.strip_suffix(class).unwrap_or("");
        format!(
            "a `SkyCoord` holds a position: write `{module}SkyCoord({})`",
            position.join(", ")
        )
    }
}
