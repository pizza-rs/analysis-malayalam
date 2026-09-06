//! Registration of Malayalam analysis components into the analysis factory.

use alloc::boxed::Box;
use alloc::vec;
use pizza_engine::analysis::AnalysisFactory;
use pizza_engine::analysis::Analyzer;
use pizza_engine::analysis::LowercaseTokenFilter;
use pizza_engine::analysis::StandardTokenizer;
use pizza_engine::analysis::TokenFilter;

use pizza_analysis_core::DecimalDigitTokenFilter;
use pizza_analysis_core::IndicNormalizationTokenFilter;

use crate::normalize::MalayalamNormalizationFilter;
use crate::stop::MalayalamStopFilter;

/// Register all Malayalam analysis components.
///
/// Registers:
/// - `"malayalam"` analyzer (NEW: indic_norm → malayalam_norm → lowercase → decimal_digit → stop)
/// - `"malayalam_normalization"` token filter
/// - `"malayalam_stop"` token filter
///
/// Note: No stemmer is available for Malayalam yet. A stemmer can be added later
/// and will slot into the pipeline after the stop filter.
pub fn register_all(factory: &mut AnalysisFactory) {
    factory.register_token_filter(
        "malayalam_normalization",
        Box::new(MalayalamNormalizationFilter::new()),
    );
    factory.register_token_filter("malayalam_stop", Box::new(MalayalamStopFilter::new()));

    let filters: Vec<Box<dyn TokenFilter>> = vec![
        Box::new(IndicNormalizationTokenFilter::new()),
        Box::new(MalayalamNormalizationFilter::new()),
        Box::new(LowercaseTokenFilter::new()),
        Box::new(DecimalDigitTokenFilter::new()),
        Box::new(MalayalamStopFilter::new()),
    ];

    factory.register_analyzer(
        "malayalam",
        Analyzer::new(vec![], Box::new(StandardTokenizer::new()), filters),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_register_all_no_panic() {
        let mut factory = AnalysisFactory::new();
        register_all(&mut factory);
    }

    #[test]
    fn test_filters_registered() {
        let mut factory = AnalysisFactory::new();
        register_all(&mut factory);
        assert!(factory
            .get_token_filter("malayalam_normalization")
            .is_some());
        assert!(factory.get_token_filter("malayalam_stop").is_some());
    }

    #[test]
    fn test_analyzer_registered() {
        let mut factory = AnalysisFactory::new();
        register_all(&mut factory);
        assert!(factory.get_analyzer("malayalam").is_some());
    }

    #[test]
    fn test_end_to_end() {
        let mut factory = AnalysisFactory::new();
        register_all(&mut factory);
        let analyzer = factory.get_analyzer("malayalam").unwrap();
        let mut text = String::from("ഒപ്പം മലയാളം ഭാഷ");
        let tokens = analyzer.analyze_and_return_tokens(&mut text);
        let terms: Vec<&str> = tokens.iter().map(|t| t.term.as_ref()).collect();
        // "ഒപ്പം" is a stop word
        assert!(!terms.contains(&"ഒപ്പം"));
        assert!(!terms.is_empty());
    }
}
