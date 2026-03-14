//! Constants used throughout the project

/// Base macro for DATA_ROOT paths - change these to update all paths
macro_rules! data_root {
    (unix) => { "/media/yrp/HD3/Shared/Projects/casinodata/data" };
    (windows) => { "D:/Shared/Projects/casinodata/data" };
    (windows_portable) => { r"C:\Users\jgell\OneDrive - Yorkville Research Partners\casino\casinodata\data" };
}

/// Nested macro for building paths modularly from DATA_ROOT
macro_rules! build_data_path {
    // Unix paths
    (unix, flatfiles) => { concat!(data_root!(unix), "/flatfiles") };
    (unix, flatfiles, csv_gz) => { concat!(data_root!(unix), "/flatfiles/csv_gz") };
    (unix, flatfiles, df_parquet) => { concat!(data_root!(unix), "/flatfiles/df_parquet") };
    (unix, flatfiles, single_issuer, std) => { concat!(data_root!(unix), "/flatfiles/single_issuer/std") };
    (unix, flatfiles, single_issuer, non_std) => { concat!(data_root!(unix), "/flatfiles/single_issuer/non_std") };
    (unix, flatfiles, df_parquet, us_stocks_sip, laboratory) => { "/home/yrp/casinodata/data/flatfiles/df_parquet/us_stocks_sip/laboratory" }; // Different base path for laboratory
    (unix, excel) => { concat!(data_root!(unix), "/excel") };
    (unix, excel, p2s) => { concat!(data_root!(unix), "/excel/p2s") };
    (unix, restful) => { concat!(data_root!(unix), "/api") };
    (unix, timeseries) => { concat!(data_root!(unix), "/timeseries") };
    
    // Windows non-portable paths
    (windows, flatfiles) => { concat!(data_root!(windows), "/flatfiles") };
    (windows, flatfiles, csv_gz) => { concat!(data_root!(windows), "/flatfiles/csv_gz") };
    (windows, flatfiles, single_issuer, std) => { concat!(data_root!(windows), "/flatfiles/single_issuer/std") };
    (windows, flatfiles, single_issuer, non_std) => { concat!(data_root!(windows), "/flatfiles/single_issuer/non_std") };
    (windows, flatfiles, df_parquet, us_stocks_sip, laboratory) => { concat!(data_root!(windows), "/flatfiles/df_parquet/us_stocks_sip/laboratory") };
    (windows, excel) => { concat!(data_root!(windows), "/excel") };
    (windows, excel, p2s) => { concat!(data_root!(windows), "/excel/p2s") };
    (windows, restful) => { concat!(data_root!(windows), "/api") };
    (windows, timeseries) => { concat!(data_root!(windows), "/timeseries") };

    // Windows portable paths  
    (windows_portable, flatfiles) => { concat!(data_root!(windows_portable), "/flatfiles") };
    (windows_portable, flatfiles, csv_gz) => { concat!(data_root!(windows_portable), "/flatfiles/csv_gz") };
    (windows_portable, flatfiles, single_issuer, std) => { concat!(data_root!(windows_portable), "/flatfiles/single_issuer/std") };
    (windows_portable, flatfiles, single_issuer, non_std) => { concat!(data_root!(windows_portable), "/flatfiles/single_issuer/non_std") };
    (windows_portable, flatfiles, df_parquet, us_stocks_sip, laboratory) => { concat!(data_root!(windows_portable), "/flatfiles/df_parquet/us_stocks_sip/laboratory") };
    (windows_portable, excel) => { concat!(data_root!(windows_portable), "/excel") };
    (windows_portable, excel, p2s) => { concat!(data_root!(windows_portable), "/excel/p2s") };
    (windows_portable, restful) => { concat!(data_root!(windows_portable), "/api") };
    (windows_portable, timeseries) => { concat!(data_root!(windows_portable), "/timeseries") };
}

/// Const path strings
/// These constants are given for three configurations
/// - Unix
/// - Windows (non-portable)
/// - Windows (portable)
///
/// portable is indicated by the inclusion of the
/// feature portable in the default feature setting
/// in the casino_rust crate's Cargo.toml file
pub mod paths {
    /// Root for all data files
    /// This is the parent directory for flatfiles, excel, etc.
    #[allow(dead_code)]
    #[cfg(unix)]
    pub const DATA_ROOT: &str = data_root!(unix);

    #[allow(dead_code)]
    #[cfg(all(windows, not(feature = "portable")))]
    pub const DATA_ROOT: &str = data_root!(windows);

    #[allow(dead_code)]
    #[cfg(all(windows, feature = "portable"))]
    pub const DATA_ROOT: &str = data_root!(windows_portable);

    /// Root for flatfiles
    #[allow(dead_code)]
    #[cfg(unix)]
    pub const FLATFILES_ROOT: &str = build_data_path!(unix, flatfiles);

    /// Root for flatfiles
    #[allow(dead_code)]
    #[cfg(all(windows, not(feature = "portable")))]
    pub const FLATFILES_ROOT: &str = build_data_path!(windows, flatfiles);

    /// Root for flatfiles
    #[allow(dead_code)]
    #[cfg(all(windows, feature = "portable"))]
    pub const FLATFILES_ROOT: &str = build_data_path!(windows_portable, flatfiles);

     /// Root for flatfiles csv_gz
    #[allow(dead_code)]
    #[cfg(unix)]
    pub const FLATFILES_CSV_GZ_ROOT: &str = build_data_path!(unix, flatfiles, csv_gz);

    /// Root for flatfiles csv_gz
    #[allow(dead_code)]
    #[cfg(all(windows, not(feature = "portable")))]
    pub const FLATFILES_CSV_GZ_ROOT: &str = build_data_path!(windows, flatfiles, csv_gz);

    /// Root for flatfiles csv_gz
    #[allow(dead_code)]
    #[cfg(all(windows, feature = "portable"))]
    pub const FLATFILES_CSV_GZ_ROOT: &str = build_data_path!(windows_portable, flatfiles, csv_gz);

    /// Root for flatfiles df_parquet
    #[allow(dead_code)]
    #[cfg(unix)]
    pub const FLATFILES_DF_PARQUET_ROOT: &str = build_data_path!(unix, flatfiles, df_parquet);

    /// Root for flatfiles df_parquet
    #[allow(dead_code)]
    #[cfg(all(windows, not(feature = "portable")))]
    pub const FLATFILES_DF_PARQUET_ROOT: &str = build_data_path!(windows, flatfiles, df_parquet);

    /// Root for flatfiles df_parquet
    #[allow(dead_code)]
    #[cfg(all(windows, feature = "portable"))]
    pub const FLATFILES_DF_PARQUET_ROOT: &str = build_data_path!(windows_portable, flatfiles, df_parquet);

    /// Root for single issuer flatfiles in formats available from Polygon.io.
    #[allow(dead_code)]
    #[cfg(unix)]
    pub const FLATFILES_SINGLE_ISSUER_STD_ROOT: &str = build_data_path!(unix, flatfiles, single_issuer, std);

    /// Root for single issuer flatfiles in formats available from Polygon.io.
    #[allow(dead_code)]
    #[cfg(all(windows, not(feature = "portable")))]
    pub const FLATFILES_SINGLE_ISSUER_STD_ROOT: &str = build_data_path!(windows, flatfiles, single_issuer, std);

    /// Root for single issuer flatfiles in formats available from Polygon.io.
    #[allow(dead_code)]
    #[cfg(all(windows, feature = "portable"))]
    pub const FLATFILES_SINGLE_ISSUER_STD_ROOT: &str = build_data_path!(windows_portable, flatfiles, single_issuer, std);

    /// Root for single issuer flatfiles in non-standard formats.
    #[allow(dead_code)]
    #[cfg(unix)]
    pub const FLATFILES_SINGLE_ISSUER_NON_STD_ROOT: &str = build_data_path!(unix, flatfiles, single_issuer, non_std);

    /// Root for single issuer flatfiles in non-standard formats.
    #[allow(dead_code)]
    #[cfg(all(windows, not(feature = "portable")))]
    pub const FLATFILES_SINGLE_ISSUER_NON_STD_ROOT: &str = build_data_path!(windows, flatfiles, single_issuer, non_std);

    /// Root for single issuer flatfiles in non-standard formats.
    #[allow(dead_code)]
    #[cfg(all(windows, feature = "portable"))]
    pub const FLATFILES_SINGLE_ISSUER_NON_STD_ROOT: &str = build_data_path!(windows_portable, flatfiles, single_issuer, non_std);

    /// Root for single issuer flatfiles in non-standard formats.
    #[allow(dead_code)]
    #[cfg(unix)]
    pub const FLATFILES_LABORATORY: &str = build_data_path!(unix, flatfiles, df_parquet, us_stocks_sip, laboratory);

    /// Root for single issuer flatfiles in non-standard formats.
    #[allow(dead_code)]
    #[cfg(all(windows, not(feature = "portable")))]
    pub const FLATFILES_LABORATORY: &str = build_data_path!(windows, flatfiles, df_parquet, us_stocks_sip, laboratory);

    /// Root for single issuer flatfiles in non-standard formats.
    #[allow(dead_code)]
    #[cfg(all(windows, feature = "portable"))]
    pub const FLATFILES_LABORATORY: &str = build_data_path!(windows_portable, flatfiles, df_parquet, us_stocks_sip, laboratory);

    /// Root for Excel workbooks
    #[allow(dead_code)]
    #[cfg(unix)]
    pub const EXCEL_ROOT: &str = build_data_path!(unix, excel);

    /// Root for Excel workbooks
    #[allow(dead_code)]
    #[cfg(all(windows, not(feature = "portable")))]
    pub const EXCEL_ROOT: &str = build_data_path!(windows, excel);

    /// Root for Excel workbooks
    #[allow(dead_code)]
    #[cfg(all(windows, feature = "portable"))]
    pub const EXCEL_ROOT: &str = build_data_path!(windows_portable, excel);

    /// Root for Excel workbooks written by p2s utility
    #[allow(dead_code)]
    #[cfg(unix)]
    pub const P2S_EXCEL_ROOT: &str = build_data_path!(unix, excel, p2s);

    /// Root for Excel workbooks
    #[allow(dead_code)]
    #[cfg(all(windows, not(feature = "portable")))]
    pub const P2S_EXCEL_ROOT: &str = build_data_path!(windows, excel, p2s);

    /// Root for Excel workbooks
    #[allow(dead_code)]
    #[cfg(all(windows, feature = "portable"))]
    pub const P2S_EXCEL_ROOT: &str = build_data_path!(windows_portable, excel, p2s);

    /// Root for RESTful API data
    #[allow(dead_code)]
    #[cfg(unix)]
    pub const RESTFUL_ROOT: &str = build_data_path!(unix, restful);

    /// Root for RESTful API data
    #[allow(dead_code)]
    #[cfg(all(windows, not(feature = "portable")))]
    pub const RESTFUL_ROOT: &str = build_data_path!(windows, restful);

    /// Root for RESTful API data
    #[allow(dead_code)]
    #[cfg(all(windows, feature = "portable"))]
    pub const RESTFUL_ROOT: &str = build_data_path!(windows_portable, restful);

    /// Root for time series data
    #[allow(dead_code)]    
    #[cfg(unix)]
    pub const TIMESERIES_ROOT: &str = build_data_path!(unix, timeseries);   
    
    /// Root for time series data
    #[allow(dead_code)]    
    #[cfg(all(windows, not(feature = "portable")))]
    pub const TIMESERIES_ROOT: &str = build_data_path!(windows, timeseries);   
    
    /// Root for time series data
    #[allow(dead_code)]    
    #[cfg(all(windows, feature = "portable"))]
    pub const TIMESERIES_ROOT: &str = build_data_path!(windows_portable, timeseries);
    
}
pub use paths::*;

/// Constant values
pub mod values {
    /// Default number of retries for network requests
    pub const DEFAULT_RETRIES: u32 = 3;

    /// Default timeout for network requests in seconds
    pub const DEFAULT_TIMEOUT: u64 = 10;

    /// Default number of threads for parallel processing
    pub const DEFAULT_NUM_THREADS: usize = 4;

    /// Default chunk size for processing data
    pub const DEFAULT_CHUNK_SIZE: usize = 1000;
    /// Default page size for paginated API requests
    pub const DEFAULT_PAGE_SIZE: usize = 100;

    /// Default number of symbols to fetch in a single request
    pub const DEFAULT_NUM_SYMBOLS: usize = 100;

    /// Default number of symbols to fetch in a single request for detailed
    /// ticker data
    pub const DEFAULT_NUM_SYMBOLS_DETAILED: usize = 1000;

    /// Default number of symbols to fetch in a single request for historical
    /// data
    pub const DEFAULT_NUM_SYMBOLS_HISTORICAL: usize = 1000;

    /// Maximum number of rows in an Excel worksheet
    pub const MAX_EXCEL_ROWS: usize = 1048576; // Excel's maximum

    /// Maximum number of columns in an Excel worksheet
    pub const MAX_EXCEL_COLS: usize = 16384; // Excel's maximum

    /// Default lookback period when aggregating flatfiles 
    /// from most recent date    
    pub const DEFAULT_LOOKBACK_DAYS: i64 = 200;

    /// Default start date for aggregating flatfiles
    pub const DEFAULT_FLATFILES_START_STR: &str = "2023-01-01";

    /// Default start date for aggregating flatfiles
    pub const DEFAULT_FLATFILES_START_DATE: chrono::NaiveDate =
        chrono::NaiveDate::from_ymd_opt(2023, 1, 1).unwrap();

}
pub use values::*;

/// Constants used for s3 file retrieval
#[allow(dead_code)]
pub mod s3_consts {
    pub const ACCESS_KEY: &str = "7c151182-4a11-4f28-a2a8-34df58b10169";
    pub const SECRET_KEY: &str = "CPuj_S62Z4Tpx_Xixhffsef2bZY6ggQB";
    pub const REGION: &str = "us-east-2";
    pub const ENDPOINT: &str = "https://files.massive.com";
    pub const BUCKET: &str = "flatfiles";
}

/// Date for cutoff of time series used in various analyses.
#[allow(dead_code)]
pub mod cache {
    /// Cutoff dated for cached data
    pub const CACHE_CUTOFF_DATE: chrono::NaiveDate =
        chrono::NaiveDate::from_ymd_opt(2023, 1, 1).unwrap();
}
pub use cache::CACHE_CUTOFF_DATE;
