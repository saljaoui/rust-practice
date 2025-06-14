pub fn edit_distance(source: &str, target: &str) -> usize {
    let s_chars: Vec<char> = source.chars().collect();
    let t_chars: Vec<char> = target.chars().collect();

    let s_len = source.len();
    let t_len = target.len();
    
    let mut dp = vec![vec![0; t_len + 1]; s_len + 1];
    
    for i in 0..=s_len {
        dp[i][0] = i;
    }
    for j in 0..=t_len {
        dp[0][j] = j;
    }

    for i in 1..=s_len {
        for j in 1..=t_len {
            if s_chars[i - 1] == t_chars[j - 1] {
                dp[i][j] = dp[i - 1][j - 1];
            } else {
                dp[i][j] = 1 + std::cmp::min(
                    std::cmp::min(
                        dp[i - 1][j],
                        dp[i][j - 1]
                    ),
                    dp[i - 1][j - 1] 
                );
            }
        }
    }
    
    dp[s_len][t_len]
}