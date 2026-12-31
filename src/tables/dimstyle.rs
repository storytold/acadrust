//! Dimension style table entry

use super::TableEntry;
use crate::document::HeaderVariables;
use crate::entities::dimension::{DimensionOverride, DimensionOverrideValue};
use crate::types::{Color, Handle};

/// A dimension style table entry (analogous to the reference DimensionStyle)
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DimStyle {
    /// Unique handle
    pub handle: Handle,
    /// Style name
    pub name: String,
    #[cfg_attr(feature = "serde", serde(default))]
    pub xref_reference: bool,
    #[cfg_attr(feature = "serde", serde(default))]
    pub xref_resolved: bool,
    #[cfg_attr(feature = "serde", serde(default))]
    pub xref_dependent: bool,
    #[cfg_attr(feature = "serde", serde(default))]
    pub xref_handle: Handle,

    // ─── Dimension line ───
    /// Dimension line color (DIMCLRD, code 176)
    pub dimclrd: i16,
    /// DWG true-color override for DIMCLRD; DXF exposes only the ACI field.
    #[cfg_attr(feature = "serde", serde(default))]
    pub dimclrd_true_color: Option<Color>,
    /// Dimension line extension (DIMDLE, code 46)
    pub dimdle: f64,
    /// Dimension line increment for continuation (DIMDLI, code 43)
    pub dimdli: f64,
    /// Dimension line gap (DIMGAP, code 147)
    pub dimgap: f64,
    /// Dimension line weight (DIMLWD, code 371)
    pub dimlwd: i16,
    /// Suppress first dimension line (DIMSD1, code 281)
    pub dimsd1: bool,
    /// Suppress second dimension line (DIMSD2, code 282)
    pub dimsd2: bool,

    // ─── Extension line ───
    /// Extension line color (DIMCLRE, code 177)
    pub dimclre: i16,
    /// DWG true-color override for DIMCLRE.
    #[cfg_attr(feature = "serde", serde(default))]
    pub dimclre_true_color: Option<Color>,
    /// Extension line extension (DIMEXE, code 44)
    pub dimexe: f64,
    /// Extension line offset (DIMEXO, code 42)
    pub dimexo: f64,
    /// Extension line weight (DIMLWE, code 372)
    pub dimlwe: i16,
    /// Suppress first extension line (DIMSE1, code 75)
    pub dimse1: bool,
    /// Suppress second extension line (DIMSE2, code 76)
    pub dimse2: bool,
    /// Fixed extension line length (DIMFXL, code 49)
    pub dimfxl: f64,
    /// Fixed extension line length on (DIMFXLON, code 290)
    pub dimfxlon: bool,

    // ─── Arrows ───
    /// Arrow size (DIMASZ, code 41)
    pub dimasz: f64,
    /// Arrow block handle (DIMBLK, code 342)
    pub dimblk: Handle,
    /// First arrow block handle (DIMBLK1, code 343)
    pub dimblk1: Handle,
    /// Second arrow block handle (DIMBLK2, code 344)
    pub dimblk2: Handle,
    /// Leader arrow block handle (DIMLDRBLK, code 341)
    pub dimldrblk: Handle,
    /// R13/R14 arrow block names, before these references became handles.
    #[cfg_attr(feature = "serde", serde(default))]
    pub dimblk_name: String,
    #[cfg_attr(feature = "serde", serde(default))]
    pub dimblk1_name: String,
    #[cfg_attr(feature = "serde", serde(default))]
    pub dimblk2_name: String,
    /// Separate arrow blocks (DIMSAH, code 173)
    pub dimsah: bool,
    /// Center mark size (DIMCEN, code 141)
    pub dimcen: f64,
    /// Tick size (DIMTSZ, code 142)
    pub dimtsz: f64,

    // ─── Text ───
    /// Dimension text color (DIMCLRT, code 178)
    pub dimclrt: i16,
    /// DWG true-color override for DIMCLRT.
    #[cfg_attr(feature = "serde", serde(default))]
    pub dimclrt_true_color: Option<Color>,
    /// Text height (DIMTXT, code 140)
    pub dimtxt: f64,
    /// Text horizontal alignment / justification (DIMJUST, code 280)
    pub dimjust: i16,
    /// Text vertical alignment (DIMTAD, code 77)
    pub dimtad: i16,
    /// Text vertical position (DIMTVP, code 145)
    pub dimtvp: f64,
    /// Text inside horizontal (DIMTIH, code 73)
    pub dimtih: bool,
    /// Text outside horizontal (DIMTOH, code 74)
    pub dimtoh: bool,
    /// Text inside extensions (DIMTIX, code 174)
    pub dimtix: bool,
    /// Suppress outside extensions (DIMSOXD, code 175)
    pub dimsoxd: bool,
    /// Text background fill mode (DIMTFILL, code 69)
    pub dimtfill: i16,
    /// Text background fill color (DIMTFILLCLR, code 70)
    pub dimtfillclr: i16,
    /// DWG true-color override for DIMTFILLCLR.
    #[cfg_attr(feature = "serde", serde(default))]
    pub dimtfillclr_true_color: Option<Color>,
    /// Text movement (DIMTMOVE, code 279)
    pub dimtmove: i16,
    /// Text direction (DIMTXTDIRECTION, code 295)
    pub dimtxtdirection: bool,
    /// R2010+ alternate measurement zero-factor and suffix.
    #[cfg_attr(feature = "serde", serde(default))]
    pub dimaltmzf: f64,
    #[cfg_attr(feature = "serde", serde(default))]
    pub dimaltmzs: String,
    /// R2010+ primary measurement zero-factor and suffix.
    #[cfg_attr(feature = "serde", serde(default))]
    pub dimmzf: f64,
    #[cfg_attr(feature = "serde", serde(default))]
    pub dimmzs: String,
    /// Text style handle (DIMTXSTY, code 340)
    pub dimtxsty_handle: Handle,
    /// Text style name
    pub dimtxsty: String,

    // ─── Scale / units ───
    /// Dimension scale factor (DIMSCALE, code 40)
    pub dimscale: f64,
    /// Linear scale factor (DIMLFAC, code 144)
    pub dimlfac: f64,
    /// Linear unit format (DIMLUNIT, code 277)
    pub dimlunit: i16,
    /// Decimal places (DIMDEC, code 271)
    pub dimdec: i16,
    /// Rounding (DIMRND, code 45)
    pub dimrnd: f64,
    /// Decimal separator (DIMDSEP, code 278)
    pub dimdsep: i16,
    /// Zero handling (DIMZIN, code 78)
    pub dimzin: i16,

    // ─── Angular ───
    /// Angular unit format (DIMAUNIT, code 275)
    pub dimaunit: i16,
    /// Angular decimal places (DIMADEC, code 179)
    pub dimadec: i16,
    /// Angular zero handling (DIMAZIN, code 79)
    pub dimazin: i16,

    // ─── Alternate units ───
    /// Alternate unit dimensioning on (DIMALT, code 170)
    pub dimalt: bool,
    /// Alternate unit scale factor (DIMALTF, code 143)
    pub dimaltf: f64,
    /// Alternate unit decimal places (DIMALTD, code 171)
    pub dimaltd: i16,
    /// Alternate unit format (DIMALTU, code 273)
    pub dimaltu: i16,
    /// Alternate unit tolerance decimal places (DIMALTTD, code 274)
    pub dimalttd: i16,
    /// Alternate unit rounding (DIMALTRND, code 148)
    pub dimaltrnd: f64,
    /// Alternate unit suffix (DIMAPOST, code 4)
    pub dimapost: String,
    /// Alternate unit zero handling (DIMALTZ, code 285)
    pub dimaltz: i16,
    /// Alternate unit tolerance zero handling (DIMALTTZ, code 286)
    pub dimalttz: i16,

    // ─── Tolerances ───
    /// Generate tolerances (DIMTOL, code 71)
    pub dimtol: bool,
    /// Limits generation (DIMLIM, code 72)
    pub dimlim: bool,
    /// Plus tolerance (DIMTP, code 47)
    pub dimtp: f64,
    /// Minus tolerance (DIMTM, code 48)
    pub dimtm: f64,
    /// Tolerance decimal places (DIMTDEC, code 272)
    pub dimtdec: i16,
    /// Tolerance scale factor (DIMTFAC, code 146)
    pub dimtfac: f64,
    /// Tolerance alignment (DIMTOLJ, code 283)
    pub dimtolj: i16,
    /// Tolerance zero handling (DIMTZIN, code 284)
    pub dimtzin: i16,

    // ─── Fit ───
    /// Text/arrow fit (DIMATFIT, code 289)
    pub dimatfit: i16,
    /// Text outside flow line (DIMTOFL, code 172)
    pub dimtofl: bool,
    /// Cursor update (DIMUPT, code 288)
    pub dimupt: bool,
    /// Dimension fit (DIMFIT, code 287) — obsolete
    pub dimfit: i16,

    // ─── Formatting ───
    /// Postfix (DIMPOST, code 3)
    pub dimpost: String,
    /// Fraction format (DIMFRAC, code 276)
    pub dimfrac: i16,
    /// Arc length symbol position (DIMARCSYM, code 90)
    pub dimarcsym: i16,
    /// Jogged radius angle (DIMJOGANG, code 50)
    pub dimjogang: f64,

    // ─── Linetype handles ───
    /// Dimension line linetype handle (code 345)
    pub dimltex_handle: Handle,
    /// Extension line 1 linetype handle (code 346)
    pub dimltex1_handle: Handle,
    /// Extension line 2 linetype handle (code 347)
    pub dimltex2_handle: Handle,

    /// Obsolete DIMUNIT (code 270)
    pub dimunit: i16,
    /// Annotative: dimensions using this style scale with the annotation scale.
    /// Persisted as XDATA under the `AcadAnnotative` application:
    /// `AnnotativeData { 1 <flag> }`.
    pub annotative: bool,
}

impl DimStyle {
    /// Create a new dimension style
    pub fn new(name: impl Into<String>) -> Self {
        DimStyle {
            handle: Handle::NULL,
            name: name.into(),
            xref_reference: false,
            xref_resolved: false,
            xref_dependent: false,
            xref_handle: Handle::NULL,
            // Dimension line
            dimclrd: 0,
            dimclrd_true_color: None,
            dimdle: 0.0,
            dimdli: 3.75,
            dimgap: 0.625,
            dimlwd: -2, // ByBlock
            dimsd1: false,
            dimsd2: false,
            // Extension line
            dimclre: 0,
            dimclre_true_color: None,
            dimexe: 1.25,
            dimexo: 0.625,
            dimlwe: -2, // ByBlock
            dimse1: false,
            dimse2: false,
            dimfxl: 1.0,
            dimfxlon: false,
            // Arrows
            dimasz: 0.18,
            dimblk: Handle::NULL,
            dimblk1: Handle::NULL,
            dimblk2: Handle::NULL,
            dimldrblk: Handle::NULL,
            dimblk_name: String::new(),
            dimblk1_name: String::new(),
            dimblk2_name: String::new(),
            dimsah: true,
            dimcen: 0.09,
            dimtsz: 0.0,
            // Text
            dimclrt: 0,
            dimclrt_true_color: None,
            dimtxt: 0.18,
            dimjust: 0,
            dimtad: 1, // Above
            dimtvp: 0.0,
            dimtih: false,
            dimtoh: false,
            dimtix: false,
            dimsoxd: false,
            dimtfill: 0,
            dimtfillclr: 0,
            dimtfillclr_true_color: None,
            dimtmove: 0,
            dimtxtdirection: false,
            dimaltmzf: 100.0,
            dimaltmzs: String::new(),
            dimmzf: 100.0,
            dimmzs: String::new(),
            dimtxsty_handle: Handle::NULL,
            dimtxsty: "Standard".to_string(),
            // Scale/units
            dimscale: 1.0,
            dimlfac: 1.0,
            dimlunit: 2,
            dimdec: 2,
            dimrnd: 0.0,
            dimdsep: 46, // '.'
            dimzin: 8,
            // Angular
            dimaunit: 0,
            dimadec: 0,
            dimazin: 0,
            // Alternate units
            dimalt: false,
            dimaltf: 25.4,
            dimaltd: 3,
            dimaltu: 2,
            dimalttd: 3,
            dimaltrnd: 0.0,
            dimapost: String::new(),
            dimaltz: 0,
            dimalttz: 0,
            // Tolerances
            dimtol: false,
            dimlim: false,
            dimtp: 0.0,
            dimtm: 0.0,
            dimtdec: 2,
            dimtfac: 1.0,
            dimtolj: 0,
            dimtzin: 8,
            // Fit
            dimatfit: 3,
            dimtofl: false,
            dimupt: false,
            dimfit: 0,
            // Formatting
            dimpost: "<>".to_string(),
            dimfrac: 0,
            dimarcsym: 0,
            dimjogang: std::f64::consts::FRAC_PI_4,
            // Linetype handles
            dimltex_handle: Handle::NULL,
            dimltex1_handle: Handle::NULL,
            dimltex2_handle: Handle::NULL,
            // Obsolete
            dimunit: 2,
            annotative: false,
        }
    }

    /// Create the standard dimension style
    pub fn standard() -> Self {
        Self::new("Standard")
    }

    /// The built-in values used for DIMSTYLE groups that a DXF leaves out.
    ///
    /// Writers may omit groups equal to the format's imperial defaults, so a
    /// reader must start from those, not from the metric values [`Self::new`]
    /// uses for freshly created styles. The differences affect zero
    /// suppression, text orientation, precision, placement and line offsets.
    pub fn dxf_defaults(name: impl Into<String>) -> Self {
        DimStyle {
            dimdli: 0.38,
            dimgap: 0.09,
            dimexe: 0.18,
            dimexo: 0.0625,
            dimsah: false,
            dimtad: 0,
            dimtih: true,
            dimtoh: true,
            dimdec: 4,
            dimtdec: 4,
            dimzin: 0,
            dimtzin: 0,
            dimaltd: 2,
            dimalttd: 2,
            dimtolj: 1,
            ..Self::new(name)
        }
    }

    /// The value of dimension variable `code` in DXF group semantics
    /// (code 50 in degrees), for `DSTYLE` override lists and diffs.
    pub(crate) fn override_value(&self, code: i16) -> Option<DimensionOverrideValue> {
        use DimensionOverrideValue as V;
        let real = |v: f64| Some(V::Real(v));
        let int = |v: i64| Some(V::Int(v));
        let boolean = |v: bool| Some(V::Int(i64::from(v)));
        Some(match code {
            3 => V::Text(self.dimpost.clone()),
            4 => V::Text(self.dimapost.clone()),
            40 => return real(self.dimscale),
            41 => return real(self.dimasz),
            42 => return real(self.dimexo),
            43 => return real(self.dimdli),
            44 => return real(self.dimexe),
            45 => return real(self.dimrnd),
            46 => return real(self.dimdle),
            47 => return real(self.dimtp),
            48 => return real(self.dimtm),
            49 => return real(self.dimfxl),
            50 => return real(self.dimjogang.to_degrees()),
            69 => return int(i64::from(self.dimtfill)),
            70 => return int(i64::from(self.dimtfillclr)),
            71 => return boolean(self.dimtol),
            72 => return boolean(self.dimlim),
            73 => return boolean(self.dimtih),
            74 => return boolean(self.dimtoh),
            75 => return boolean(self.dimse1),
            76 => return boolean(self.dimse2),
            77 => return int(i64::from(self.dimtad)),
            78 => return int(i64::from(self.dimzin)),
            79 => return int(i64::from(self.dimazin)),
            90 => return int(i64::from(self.dimarcsym)),
            140 => return real(self.dimtxt),
            141 => return real(self.dimcen),
            142 => return real(self.dimtsz),
            143 => return real(self.dimaltf),
            144 => return real(self.dimlfac),
            145 => return real(self.dimtvp),
            146 => return real(self.dimtfac),
            147 => return real(self.dimgap),
            148 => return real(self.dimaltrnd),
            170 => return boolean(self.dimalt),
            171 => return int(i64::from(self.dimaltd)),
            172 => return boolean(self.dimtofl),
            173 => return boolean(self.dimsah),
            174 => return boolean(self.dimtix),
            175 => return boolean(self.dimsoxd),
            176 => return int(i64::from(self.dimclrd)),
            177 => return int(i64::from(self.dimclre)),
            178 => return int(i64::from(self.dimclrt)),
            179 => return int(i64::from(self.dimadec)),
            270 => return int(i64::from(self.dimunit)),
            271 => return int(i64::from(self.dimdec)),
            272 => return int(i64::from(self.dimtdec)),
            273 => return int(i64::from(self.dimaltu)),
            274 => return int(i64::from(self.dimalttd)),
            275 => return int(i64::from(self.dimaunit)),
            276 => return int(i64::from(self.dimfrac)),
            277 => return int(i64::from(self.dimlunit)),
            278 => return int(i64::from(self.dimdsep)),
            279 => return int(i64::from(self.dimtmove)),
            280 => return int(i64::from(self.dimjust)),
            281 => return boolean(self.dimsd1),
            282 => return boolean(self.dimsd2),
            283 => return int(i64::from(self.dimtolj)),
            284 => return int(i64::from(self.dimtzin)),
            285 => return int(i64::from(self.dimaltz)),
            286 => return int(i64::from(self.dimalttz)),
            287 => return int(i64::from(self.dimfit)),
            288 => return boolean(self.dimupt),
            289 => return int(i64::from(self.dimatfit)),
            290 => return boolean(self.dimfxlon),
            294 | 295 => return boolean(self.dimtxtdirection),
            340 => return Some(V::Handle(self.dimtxsty_handle)),
            341 => return Some(V::Handle(self.dimldrblk)),
            342 => return Some(V::Handle(self.dimblk)),
            343 => return Some(V::Handle(self.dimblk1)),
            344 => return Some(V::Handle(self.dimblk2)),
            345 => return Some(V::Handle(self.dimltex_handle)),
            346 => return Some(V::Handle(self.dimltex1_handle)),
            347 => return Some(V::Handle(self.dimltex2_handle)),
            371 => return int(i64::from(self.dimlwd)),
            372 => return int(i64::from(self.dimlwe)),
            _ => return None,
        })
    }

    /// Apply one `DSTYLE` override (DXF group semantics) to this style.
    /// Unknown codes and unusable value types are ignored; the override
    /// itself stays on the dimension either way.
    pub(crate) fn apply_override(&mut self, code: i16, value: &DimensionOverrideValue) {
        let as_f64 = |v: &DimensionOverrideValue| match v {
            DimensionOverrideValue::Real(f) => Some(*f),
            DimensionOverrideValue::Int(i) => Some(*i as f64),
            _ => None,
        };
        let as_i64 = |v: &DimensionOverrideValue| match v {
            DimensionOverrideValue::Real(f) => Some(*f as i64),
            DimensionOverrideValue::Int(i) => Some(*i),
            _ => None,
        };
        let as_bool = |v: &DimensionOverrideValue| as_i64(v).map(|i| i != 0);
        macro_rules! set_real {
            ($field:ident) => {
                if let Some(v) = as_f64(value) {
                    self.$field = v;
                }
            };
        }
        match code {
            3 => {
                if let DimensionOverrideValue::Text(s) = value {
                    self.dimpost = s.clone();
                }
            }
            4 => {
                if let DimensionOverrideValue::Text(s) = value {
                    self.dimapost = s.clone();
                }
            }
            40 => set_real!(dimscale),
            41 => set_real!(dimasz),
            42 => set_real!(dimexo),
            43 => set_real!(dimdli),
            44 => set_real!(dimexe),
            45 => set_real!(dimrnd),
            46 => set_real!(dimdle),
            47 => set_real!(dimtp),
            48 => set_real!(dimtm),
            49 => set_real!(dimfxl),
            140 => set_real!(dimtxt),
            141 => set_real!(dimcen),
            142 => set_real!(dimtsz),
            143 => set_real!(dimaltf),
            144 => set_real!(dimlfac),
            145 => set_real!(dimtvp),
            146 => set_real!(dimtfac),
            147 => set_real!(dimgap),
            148 => set_real!(dimaltrnd),
            50 => {
                if let Some(deg) = as_f64(value) {
                    self.dimjogang = deg.to_radians();
                }
            }
            69 => {
                if let Some(v) = as_i64(value) {
                    self.dimtfill = v as i16;
                }
            }
            70 => {
                if let Some(v) = as_i64(value) {
                    self.dimtfillclr = v as i16;
                    self.dimtfillclr_true_color = None;
                }
            }
            71 => {
                if let Some(v) = as_bool(value) {
                    self.dimtol = v;
                }
            }
            72 => {
                if let Some(v) = as_bool(value) {
                    self.dimlim = v;
                }
            }
            73 => {
                if let Some(v) = as_bool(value) {
                    self.dimtih = v;
                }
            }
            74 => {
                if let Some(v) = as_bool(value) {
                    self.dimtoh = v;
                }
            }
            75 => {
                if let Some(v) = as_bool(value) {
                    self.dimse1 = v;
                }
            }
            76 => {
                if let Some(v) = as_bool(value) {
                    self.dimse2 = v;
                }
            }
            77 => {
                if let Some(v) = as_i64(value) {
                    self.dimtad = v as i16;
                }
            }
            78 => {
                if let Some(v) = as_i64(value) {
                    self.dimzin = v as i16;
                }
            }
            79 => {
                if let Some(v) = as_i64(value) {
                    self.dimazin = v as i16;
                }
            }
            90 => {
                if let Some(v) = as_i64(value) {
                    self.dimarcsym = v as i16;
                }
            }
            170 => {
                if let Some(v) = as_bool(value) {
                    self.dimalt = v;
                }
            }
            171 => {
                if let Some(v) = as_i64(value) {
                    self.dimaltd = v as i16;
                }
            }
            172 => {
                if let Some(v) = as_bool(value) {
                    self.dimtofl = v;
                }
            }
            173 => {
                if let Some(v) = as_bool(value) {
                    self.dimsah = v;
                }
            }
            174 => {
                if let Some(v) = as_bool(value) {
                    self.dimtix = v;
                }
            }
            175 => {
                if let Some(v) = as_bool(value) {
                    self.dimsoxd = v;
                }
            }
            176 => {
                if let Some(v) = as_i64(value) {
                    self.dimclrd = v as i16;
                    self.dimclrd_true_color = None;
                }
            }
            177 => {
                if let Some(v) = as_i64(value) {
                    self.dimclre = v as i16;
                    self.dimclre_true_color = None;
                }
            }
            178 => {
                if let Some(v) = as_i64(value) {
                    self.dimclrt = v as i16;
                    self.dimclrt_true_color = None;
                }
            }
            179 => {
                if let Some(v) = as_i64(value) {
                    self.dimadec = v as i16;
                }
            }
            270 => {
                if let Some(v) = as_i64(value) {
                    self.dimunit = v as i16;
                }
            }
            271 => {
                if let Some(v) = as_i64(value) {
                    self.dimdec = v as i16;
                }
            }
            272 => {
                if let Some(v) = as_i64(value) {
                    self.dimtdec = v as i16;
                }
            }
            273 => {
                if let Some(v) = as_i64(value) {
                    self.dimaltu = v as i16;
                }
            }
            274 => {
                if let Some(v) = as_i64(value) {
                    self.dimalttd = v as i16;
                }
            }
            275 => {
                if let Some(v) = as_i64(value) {
                    self.dimaunit = v as i16;
                }
            }
            276 => {
                if let Some(v) = as_i64(value) {
                    self.dimfrac = v as i16;
                }
            }
            277 => {
                if let Some(v) = as_i64(value) {
                    self.dimlunit = v as i16;
                }
            }
            278 => {
                if let Some(v) = as_i64(value) {
                    self.dimdsep = v as i16;
                }
            }
            279 => {
                if let Some(v) = as_i64(value) {
                    self.dimtmove = v as i16;
                }
            }
            280 => {
                if let Some(v) = as_i64(value) {
                    self.dimjust = v as i16;
                }
            }
            281 => {
                if let Some(v) = as_bool(value) {
                    self.dimsd1 = v;
                }
            }
            282 => {
                if let Some(v) = as_bool(value) {
                    self.dimsd2 = v;
                }
            }
            283 => {
                if let Some(v) = as_i64(value) {
                    self.dimtolj = v as i16;
                }
            }
            284 => {
                if let Some(v) = as_i64(value) {
                    self.dimtzin = v as i16;
                }
            }
            285 => {
                if let Some(v) = as_i64(value) {
                    self.dimaltz = v as i16;
                }
            }
            286 => {
                if let Some(v) = as_i64(value) {
                    self.dimalttz = v as i16;
                }
            }
            287 => {
                if let Some(v) = as_i64(value) {
                    self.dimfit = v as i16;
                }
            }
            288 => {
                if let Some(v) = as_bool(value) {
                    self.dimupt = v;
                }
            }
            289 => {
                if let Some(v) = as_i64(value) {
                    self.dimatfit = v as i16;
                }
            }
            290 => {
                if let Some(v) = as_bool(value) {
                    self.dimfxlon = v;
                }
            }
            294 | 295 => {
                if let Some(v) = as_bool(value) {
                    self.dimtxtdirection = v;
                }
            }
            340 => match value {
                DimensionOverrideValue::Handle(h) => self.dimtxsty_handle = *h,
                DimensionOverrideValue::Text(s) => self.dimtxsty = s.clone(),
                _ => {}
            },
            341 => {
                if let DimensionOverrideValue::Handle(h) = value {
                    self.dimldrblk = *h;
                }
            }
            342 => match value {
                DimensionOverrideValue::Handle(h) => self.dimblk = *h,
                DimensionOverrideValue::Text(s) => self.dimblk_name = s.clone(),
                _ => {}
            },
            343 => match value {
                DimensionOverrideValue::Handle(h) => self.dimblk1 = *h,
                DimensionOverrideValue::Text(s) => self.dimblk1_name = s.clone(),
                _ => {}
            },
            344 => match value {
                DimensionOverrideValue::Handle(h) => self.dimblk2 = *h,
                DimensionOverrideValue::Text(s) => self.dimblk2_name = s.clone(),
                _ => {}
            }
            345 => {
                if let DimensionOverrideValue::Handle(h) = value {
                    self.dimltex_handle = *h;
                }
            }
            346 => {
                if let DimensionOverrideValue::Handle(h) = value {
                    self.dimltex1_handle = *h;
                }
            }
            347 => {
                if let DimensionOverrideValue::Handle(h) = value {
                    self.dimltex2_handle = *h;
                }
            }
            371 => {
                if let Some(v) = as_i64(value) {
                    self.dimlwd = v as i16;
                }
            }
            372 => {
                if let Some(v) = as_i64(value) {
                    self.dimlwe = v as i16;
                }
            }
            _ => {}
        }
    }

    /// The style formed by a DWG header's current dimension variables: the
    /// values a dimension with a null style handle renders with.
    pub(crate) fn from_header_vars(header: &HeaderVariables) -> DimStyle {
        let mut ds = Self::dxf_defaults(header.current_dimstyle_name.clone());
        ds.dimpost = header.dim_post.clone();
        ds.dimapost = header.dim_alt_post.clone();
        ds.dimscale = header.dim_scale;
        ds.dimasz = header.dim_arrow_size;
        ds.dimexo = header.dim_ext_line_offset;
        ds.dimdli = header.dim_line_increment;
        ds.dimexe = header.dim_ext_line_extension;
        ds.dimrnd = header.dim_rounding;
        ds.dimdle = header.dim_line_extension;
        ds.dimtp = header.dim_tolerance_plus;
        ds.dimtm = header.dim_tolerance_minus;
        ds.dimfxl = header.dim_fixed_ext_line_length;
        ds.dimjogang = header.dim_jog_angle;
        ds.dimtfill = header.dim_text_fill;
        ds.dimtfillclr = header.dim_text_fill_color.approximate_index();
        ds.dimtfillclr_true_color = header.dim_text_fill_color.to_true_color_value().map(|_| header.dim_text_fill_color);
        ds.dimtol = header.dim_tolerance;
        ds.dimlim = header.dim_limits;
        ds.dimtih = header.dim_text_inside_horizontal;
        ds.dimtoh = header.dim_text_outside_horizontal;
        ds.dimse1 = header.dim_suppress_ext1;
        ds.dimse2 = header.dim_suppress_ext2;
        ds.dimtad = header.dim_text_above;
        ds.dimzin = header.dim_zero_suppression;
        ds.dimazin = header.dim_alt_zero_suppression;
        ds.dimarcsym = header.dim_arc_symbol;
        ds.dimtxt = header.dim_text_height;
        ds.dimcen = header.dim_center_mark;
        ds.dimtsz = header.dim_tick_size;
        ds.dimaltf = header.dim_alt_scale;
        ds.dimlfac = header.dim_linear_scale;
        ds.dimtvp = header.dim_text_vertical_pos;
        ds.dimtfac = header.dim_tolerance_scale;
        ds.dimgap = header.dim_line_gap;
        ds.dimaltrnd = header.dim_alt_rounding;
        ds.dimalt = header.dim_alternate_units;
        ds.dimaltd = header.dim_alt_decimal_places;
        ds.dimtofl = header.dim_force_line_inside;
        ds.dimsah = header.dim_separate_arrows;
        ds.dimtix = header.dim_force_text_inside;
        ds.dimsoxd = header.dim_suppress_outside_ext;
        ds.dimclrd_true_color = header.dim_line_color.to_true_color_value().map(|_| header.dim_line_color);
        ds.dimclrd = header.dim_line_color.approximate_index();
        ds.dimclre_true_color = header.dim_ext_line_color.to_true_color_value().map(|_| header.dim_ext_line_color);
        ds.dimclre = header.dim_ext_line_color.approximate_index();
        ds.dimclrt_true_color = header.dim_text_color.to_true_color_value().map(|_| header.dim_text_color);
        ds.dimclrt = header.dim_text_color.approximate_index();
        ds.dimadec = header.dim_angular_decimal_places;
        ds.dimunit = header.dim_unit;
        ds.dimdec = header.dim_decimal_places;
        ds.dimtdec = header.dim_tolerance_decimal_places;
        ds.dimaltu = header.dim_alt_units_format;
        ds.dimalttd = header.dim_alt_tolerance_decimal_places;
        ds.dimaunit = header.dim_angular_units;
        ds.dimfrac = header.dim_fraction_format;
        ds.dimlunit = header.dim_linear_unit_format;
        ds.dimdsep = header.dim_decimal_separator as i32 as i16;
        ds.dimtmove = header.dim_text_movement;
        ds.dimjust = header.dim_horizontal_justification;
        ds.dimsd1 = header.dim_suppress_line1;
        ds.dimsd2 = header.dim_suppress_line2;
        ds.dimtolj = header.dim_tolerance_justification;
        ds.dimtzin = header.dim_tolerance_zero_suppression;
        ds.dimaltz = header.dim_alt_tolerance_zero_suppression;
        ds.dimalttz = header.dim_alt_tolerance_zero_tight;
        ds.dimfit = header.dim_fit_r13;
        ds.dimupt = header.dim_user_positioned_text;
        ds.dimatfit = header.dim_fit;
        ds.dimfxlon = header.dim_fixed_ext_line_on;
        ds.dimtxtdirection = header.dim_text_direction;
        ds.dimtxsty_handle = header.dim_text_style_handle;
        ds.dimtxsty = header.dim_text_style_name.clone();
        ds.dimldrblk = header.dim_leader_arrow_block_handle;
        ds.dimblk = header.dim_arrow_block_handle;
        ds.dimblk1 = header.dim_arrow_block1_handle;
        ds.dimblk2 = header.dim_arrow_block2_handle;
        ds.dimblk_name = header.dim_arrow_block.clone();
        ds.dimblk1_name = header.dim_arrow_block1.clone();
        ds.dimblk2_name = header.dim_arrow_block2.clone();
        ds.dimltex_handle = header.dim_linetype_handle;
        ds.dimltex1_handle = header.dim_linetype1_handle;
        ds.dimltex2_handle = header.dim_linetype2_handle;
        ds.dimlwd = header.dim_line_weight;
        ds.dimlwe = header.dim_ext_line_weight;
        ds
    }

    /// Difference of this style over `base`, as override entries in code
    /// order: every dimension variable whose value differs.
    pub(crate) fn overrides_over(&self, base: &DimStyle) -> Vec<DimensionOverride> {
        OVERRIDE_CODES
            .iter()
            .filter_map(|&code| {
                let value = self.override_value(code)?;
                if base.override_value(code).as_ref() == Some(&value) {
                    None
                } else {
                    Some(DimensionOverride { code, value })
                }
            })
            .collect()
    }
}

/// Dimension-variable codes an override list can carry, in emission order.
pub(crate) const OVERRIDE_CODES: &[i16] = &[
    3, 4, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78,
    90, 140, 141, 142, 143, 144, 145, 146, 147, 148, 170, 171, 172, 173, 174, 175, 176, 177,
    79, 178, 179, 270, 271, 272, 273, 274, 275, 276, 277, 278, 279, 280, 281, 282, 283, 284, 285,
    286, 287, 288, 289, 290, 294, 340, 341, 342, 343, 344, 345, 346, 347, 371, 372,
];

impl TableEntry for DimStyle {
    fn handle(&self) -> Handle {
        self.handle
    }

    fn set_handle(&mut self, handle: Handle) {
        self.handle = handle;
    }

    fn name(&self) -> &str {
        &self.name
    }

    fn set_name(&mut self, name: String) {
        self.name = name;
    }

    fn is_standard(&self) -> bool {
        self.name == "Standard"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::dimension::DimensionOverrideValue;

    #[test]
    fn header_vars_diff_against_style_is_the_override_list() {
        // The R14 shape: the style record holds defaults, the header holds
        // the current values a null-handle dimension renders with.
        let mut header = crate::document::CadDocument::new().header;
        header.dim_text_height = 2.5;
        header.dim_arrow_size = 3.0;
        header.dim_scale = 3.0;
        header.dim_text_above = 0;
        let style = DimStyle::dxf_defaults("Standard");
        let from_header = DimStyle::from_header_vars(&header);
        let diff = from_header.overrides_over(&style);
        let get = |code: i16| {
            diff.iter()
                .find(|o| o.code == code)
                .map(|o| &o.value)
        };
        assert_eq!(get(140), Some(&DimensionOverrideValue::Real(2.5)));
        assert_eq!(get(41), Some(&DimensionOverrideValue::Real(3.0)));
        assert_eq!(get(40), Some(&DimensionOverrideValue::Real(3.0)));
        assert_eq!(get(77), None);
    }

    #[test]
    fn apply_override_roundtrips_through_override_value() {
        let mut style = DimStyle::dxf_defaults("Standard");
        style.apply_override(41, &DimensionOverrideValue::Real(3.0));
        style.apply_override(271, &DimensionOverrideValue::Int(2));
        style.apply_override(74, &DimensionOverrideValue::Int(0));
        assert_eq!(style.dimasz, 3.0);
        assert_eq!(style.dimdec, 2);
        assert!(!style.dimtoh);
        assert_eq!(
            style.override_value(41),
            Some(DimensionOverrideValue::Real(3.0))
        );
    }
}
