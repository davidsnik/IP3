use std::fmt::Display;

#[derive(Debug, Default, Clone, PartialEq)]
pub enum LocalisationMode {
    StaticRefCorrelation,
    PairwiseCorrelation,
    #[default]
    DynamicRefCorrelation,
}

impl LocalisationMode {
    pub const ALL: [LocalisationMode; 3] = [
        LocalisationMode::StaticRefCorrelation,
        LocalisationMode::PairwiseCorrelation,
        LocalisationMode::DynamicRefCorrelation,
    ];
}

impl Display for LocalisationMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                LocalisationMode::StaticRefCorrelation => "Static Ref Correlation",
                LocalisationMode::PairwiseCorrelation => "Pairwise Correlation",
                LocalisationMode::DynamicRefCorrelation => "Dynamic Ref Correlation",
            }
        )
    }
}