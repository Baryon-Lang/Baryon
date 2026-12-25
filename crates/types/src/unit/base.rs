//! The base units every unit reduces to: `AstroPy` 8's irreducible units.

/// One base unit: a unit no other unit is defined through. Every unit reduces to a scale
/// times a product of these (a [`Dimension`](super::Dimension)).
///
/// The list is `AstroPy` 8's irreducible units, in the same kinds, so that a quantity's kind
/// here is its kind in `AstroPy`: the seven SI base units, the radian, and units of counting and
/// of detectors that astronomy data carries. The degrees Celsius and Fahrenheit and the dex are
/// in the list because `AstroPy` makes them irreducible: a temperature with an offset and a
/// logarithm have no scale to kelvin or to a plain number, so they convert only through rules of
/// their own.
///
/// ```
/// use types::BaseUnit;
///
/// assert_eq!(BaseUnit::Metre.symbol(), "m");
/// assert_eq!(BaseUnit::ALL.len(), BaseUnit::COUNT);
/// assert_eq!(BaseUnit::ALL[BaseUnit::Photon.index()], BaseUnit::Photon);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum BaseUnit {
    /// The metre, `m`: length.
    Metre,
    /// The kilogram, `kg`: mass.
    Kilogram,
    /// The second, `s`: time.
    Second,
    /// The ampere, `A`: electric current.
    Ampere,
    /// The kelvin, `K`: temperature.
    Kelvin,
    /// The mole, `mol`: amount of substance.
    Mole,
    /// The candela, `cd`: luminous intensity.
    Candela,
    /// The radian, `rad`: angle. `AstroPy` keeps an angle a kind of its own, so `rad` and `deg`
    /// are not plain numbers, and a steradian is `rad2`.
    Radian,
    /// The bit, `bit`: information. A byte is 8 bits.
    Bit,
    /// The count, `ct`: a number of events.
    Count,
    /// The photon, `ph`.
    Photon,
    /// The electron, `electron`: a number of electrons, as a detector counts them.
    Electron,
    /// The pixel, `pix`.
    Pixel,
    /// The voxel, `vox`: a pixel of a volume.
    Voxel,
    /// The spectral channel, `chan`.
    Channel,
    /// The histogram bin, `bin`.
    Bin,
    /// The radio beam, `beam`: the solid angle a radio telescope's beam covers.
    Beam,
    /// The analog-to-digital unit, `adu`: a detector's raw reading.
    AnalogDigitalUnit,
    /// The data number, `DN`: a raw value as an instrument stores it.
    DataNumber,
    /// The maggy, `mgy`: the linear flux of an object of magnitude zero.
    Maggy,
    /// The `Sun` unit, `AstroPy`'s relative unit for quantities given as a multiple of the Sun's.
    Sun,
    /// The degree Celsius, `deg_C`: a temperature measured from an offset zero.
    DegreeCelsius,
    /// The dex, `dex`: a base-10 logarithm.
    Dex,
    /// The degree Fahrenheit, `deg_F`: a temperature measured from another offset zero.
    DegreeFahrenheit,
    /// The redshift, `redshift`: a cosmological redshift, a kind of its own in `AstroPy`'s
    /// `cosmology.units` so that a cosmology can turn it into a distance or a temperature.
    Redshift,
    /// Little h, `littleh`: the Hubble constant in units of 100 km / s / Mpc, left as a unit in a
    /// quantity such as 10 Mpc / h until a value is chosen for it.
    LittleH,
}

impl BaseUnit {
    /// How many base units there are.
    pub const COUNT: usize = 26;

    /// Every base unit, in [`index`](Self::index) order.
    pub const ALL: [Self; Self::COUNT] = [
        Self::Metre,
        Self::Kilogram,
        Self::Second,
        Self::Ampere,
        Self::Kelvin,
        Self::Mole,
        Self::Candela,
        Self::Radian,
        Self::Bit,
        Self::Count,
        Self::Photon,
        Self::Electron,
        Self::Pixel,
        Self::Voxel,
        Self::Channel,
        Self::Bin,
        Self::Beam,
        Self::AnalogDigitalUnit,
        Self::DataNumber,
        Self::Maggy,
        Self::Sun,
        Self::DegreeCelsius,
        Self::Dex,
        Self::DegreeFahrenheit,
        Self::Redshift,
        Self::LittleH,
    ];

    /// The unit's position in [`ALL`](Self::ALL), from 0.
    #[must_use]
    pub fn index(self) -> usize {
        self as usize
    }

    /// The symbol `AstroPy` writes for the unit: `m`, `kg`, `ph`, `deg_C`.
    #[must_use]
    pub fn symbol(self) -> &'static str {
        match self {
            Self::Metre => "m",
            Self::Kilogram => "kg",
            Self::Second => "s",
            Self::Ampere => "A",
            Self::Kelvin => "K",
            Self::Mole => "mol",
            Self::Candela => "cd",
            Self::Radian => "rad",
            Self::Bit => "bit",
            Self::Count => "ct",
            Self::Photon => "ph",
            Self::Electron => "electron",
            Self::Pixel => "pix",
            Self::Voxel => "vox",
            Self::Channel => "chan",
            Self::Bin => "bin",
            Self::Beam => "beam",
            Self::AnalogDigitalUnit => "adu",
            Self::DataNumber => "DN",
            Self::Maggy => "mgy",
            Self::Sun => "Sun",
            Self::DegreeCelsius => "deg_C",
            Self::Dex => "dex",
            Self::DegreeFahrenheit => "deg_F",
            Self::Redshift => "redshift",
            Self::LittleH => "littleh",
        }
    }

    /// The base unit `AstroPy` writes as `symbol`, or `None` for any other text.
    #[must_use]
    pub fn from_symbol(symbol: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|unit| unit.symbol() == symbol)
    }
}
