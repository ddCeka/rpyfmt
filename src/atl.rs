use std::{collections::HashMap, path::PathBuf, sync::LazyLock};

static INCOMPATIBLE_PROPS: LazyLock<HashMap<&'static str, &'static [&'static str]>> =
    LazyLock::new(|| {
        HashMap::from([
            (
                "alignaround",
                &["xaround", "yaround", "xanchoraround", "yanchoraround"][..],
            ),
            ("align", &["xanchor", "yanchor", "xpos", "ypos"][..]),
            ("anchor", &["xanchor", "yanchor"][..]),
            ("angle", &["xpos", "ypos"][..]),
            ("anchorangle", &["xangle", "yangle"][..]),
            (
                "around",
                &["xaround", "yaround", "xanchoraround", "yanchoraround"][..],
            ),
            ("offset", &["xoffset", "yoffset"][..]),
            ("pos", &["xpos", "ypos"][..]),
            ("radius", &["xpos", "ypos"][..]),
            ("anchorradius", &["xanchor", "yanchor"][..]),
            ("size", &["xsize", "ysize"][..]),
            ("xalign", &["xpos", "xanchor"][..]),
            ("xcenter", &["xpos", "xanchor"][..]),
            ("xycenter", &["xpos", "ypos", "xanchor", "yanchor"][..]),
            ("xysize", &["xsize", "ysize"][..]),
            ("yalign", &["ypos", "yanchor"][..]),
            ("ycenter", &["ypos", "yanchor"][..]),
        ])
    });

const COMPATIBLE_PAIRS: &[(&str, &str)] = &[("radius", "angle"), ("anchorradius", "anchorangle")];

#[derive(Debug, Clone, Default)]
pub struct RawBlock {
    pub loc: (PathBuf, usize),
    pub statements: Vec<Option<AtlStatement>>,
    pub animation: bool,
}

#[derive(Debug, Clone, Default)]
pub struct RawRepeat {
    pub loc: (PathBuf, usize),
    pub repeats: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct RawContainsExpr {
    pub loc: (PathBuf, usize),
    pub expr: String,
}

#[derive(Debug, Clone, Default)]
pub struct RawChild {
    pub loc: (PathBuf, usize),
    pub child: RawBlock,
}

#[derive(Debug, Clone, Default)]
pub struct RawParallel {
    pub loc: (PathBuf, usize),
    pub block: RawBlock,
}

#[derive(Debug, Clone, Default)]
pub struct RawChoice {
    pub loc: (PathBuf, usize),
    pub chance: String,
    pub block: RawBlock,
}

#[derive(Debug, Clone, Default)]
pub struct RawOn {
    pub loc: (PathBuf, usize),
    pub names: Vec<String>,
    pub block: RawBlock,
}

#[derive(Debug, Clone, Default)]
pub struct RawTime {
    pub loc: (PathBuf, usize),
    pub time: String,
}

#[derive(Debug, Clone, Default)]
pub struct RawFunction {
    pub loc: (PathBuf, usize),
    pub expr: String,
}

#[derive(Debug, Clone, Default)]
pub struct RawEvent {
    pub loc: (PathBuf, usize),
    pub name: String,
}

#[derive(Debug, Clone, Default)]
pub struct RawMultipurpose {
    pub loc: (PathBuf, usize),
    pub warper: Option<String>,
    warp_function: Option<String>,
    pub duration: Option<String>,
    pub properties: Vec<(String, String)>,
    pub expressions: Vec<(String, Option<String>)>,
    splines: Vec<(String, Vec<String>)>,
    revolution: Option<String>,
    circles: Option<String>,
}

impl RawMultipurpose {
    pub fn new(loc: (PathBuf, usize)) -> Self {
        Self {
            loc,
            ..Default::default()
        }
    }

    pub fn add_warper(
        &mut self,
        name: Option<String>,
        duration: Option<String>,
        warp_function: Option<String>,
    ) {
        self.warper = name;
        self.duration = duration;
        self.warp_function = warp_function;
    }

    pub fn add_revolution(&mut self, revolution: String) {
        self.revolution = Some(revolution);
    }

    pub fn add_circles(&mut self, circles: String) {
        self.circles = Some(circles);
    }

    pub fn add_spline(&mut self, name: String, exprs: Vec<String>) {
        self.splines.push((name, exprs));
    }

    pub fn add_property(&mut self, name: String, exprs: String) -> Option<String> {
        let default_new = [name.as_str()];
        let newly_set = INCOMPATIBLE_PROPS
            .get(name.as_str())
            .copied()
            .unwrap_or(&default_new);

        let mut old_prop = None;
        for (old, _) in &self.properties {
            let default_old = [old.as_str()];
            let iprops = INCOMPATIBLE_PROPS
                .get(old.as_str())
                .copied()
                .unwrap_or(&default_old);

            if newly_set.iter().all(|x| iprops.contains(x)) {
                old_prop = Some(old.clone());
            }
        }

        self.properties.push((name.clone(), exprs));

        if let Some(ref old) = old_prop {
            let is_compatible = COMPATIBLE_PAIRS
                .iter()
                .any(|&(a, b)| (a == old && b == name) || (a == name && b == old));

            if is_compatible {
                old_prop = None;
            }
        }

        old_prop
    }

    pub fn add_expression(&mut self, expr: String, with_clause: Option<String>) {
        self.expressions.push((expr, with_clause));
    }
}

#[derive(Debug, Clone)]
pub enum AtlStatement {
    RawRepeat(RawRepeat),
    RawBlock(RawBlock),
    RawContainsExpr(RawContainsExpr),
    RawChild(RawChild),
    RawParallel(RawParallel),
    RawChoice(RawChoice),
    RawOn(RawOn),
    RawTime(RawTime),
    RawFunction(RawFunction),
    RawEvent(RawEvent),
    RawMultipurpose(RawMultipurpose),
}

impl AtlStatement {
    pub fn line_number(&self) -> usize {
        match self {
            AtlStatement::RawRepeat(node) => node.loc.1,
            AtlStatement::RawBlock(node) => node.loc.1,
            AtlStatement::RawContainsExpr(node) => node.loc.1,
            AtlStatement::RawChild(node) => node.loc.1,
            AtlStatement::RawParallel(node) => node.loc.1,
            AtlStatement::RawChoice(node) => node.loc.1,
            AtlStatement::RawOn(node) => node.loc.1,
            AtlStatement::RawTime(node) => node.loc.1,
            AtlStatement::RawFunction(node) => node.loc.1,
            AtlStatement::RawEvent(node) => node.loc.1,
            AtlStatement::RawMultipurpose(node) => node.loc.1,
        }
    }
}
