use std::fmt::Display;

#[derive(Debug, Default, Clone, PartialEq)]
pub enum LocalisationMode {
    StaticRefCorrelation,
    PairwiseCorrelation,
    DynamicRefCorrelation,
    #[default]
    AmbiguityDynamicRef,
}

impl LocalisationMode {
    pub const ALL: [LocalisationMode; 4] = [
        LocalisationMode::StaticRefCorrelation,
        LocalisationMode::PairwiseCorrelation,
        LocalisationMode::DynamicRefCorrelation,
        LocalisationMode::AmbiguityDynamicRef,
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
                LocalisationMode::AmbiguityDynamicRef => "Ambiguity Dynamic Ref"
            }
        )
    }
}