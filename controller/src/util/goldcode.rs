const MAX_QUALITY: u32 = 10;

fn signal_accumulation(mut signal: u32) -> u32 {

    let mut correlations: [u32; 16] = [0; 16];

    let original_signal = signal;

    for i in 0..16 {
        signal >>= 1;
        // if signal & 1 == 1 {signal >>= 1; signal |= 2147483648} else {signal >>= 1};
        let correlation = (original_signal & signal).count_ones();
        correlations[i] = correlation;
    }

    let accumulation = correlations.iter().fold(0u32, |acc, elem| acc + elem);

    accumulation

}

async fn find_best_in_interval(start_index: u32, end_index: u32) -> [u32; 307990] {
    let mut max: u32;
    let mut second_max: u32;

    let mut all_signals = [0; 307990];
    let mut index = 0;

    for mut signal in start_index..=end_index {

        max = signal.count_ones();

        if max < MAX_QUALITY {
            continue;
        }

        second_max = 0;
        let original_signal = signal;

        for _ in 0..32 {
            signal >>= 1;
            // if signal & 1 == 1 {signal >>= 1; signal |= 2147483648} else {signal >>= 1};
            let correlation = (original_signal & signal).count_ones();
            if correlation > second_max {
                second_max = correlation;
            }
        }

        let quality = max - second_max;

        if quality == MAX_QUALITY {
            all_signals[index] = original_signal;
            index += 1;
        }

    }

    all_signals

}

// Note that this is not the optimised version
// This does not split the interval up into multiple tasks
// The version used for benchmarking is not included in this file
async fn find_gold_code() -> u32 {
    let results = find_best_in_interval(0, u32::MAX).await;

    let accumulations = results.iter().map(|&signal| signal_accumulation(signal)).collect::<Vec<u32>>();

    let min = *accumulations.iter().min_by(|x, y| x.cmp(y)).unwrap();

    let best_signals = accumulations.into_iter().enumerate().filter(|(_, acc)| acc <= &min).map(|(i, _)| results[i]).collect::<Vec<u32>>();

    println!("{:?}", best_signals);

    best_signals[0]
}