#![no_main]

libfuzzer_sys::fuzz_target!(|data: &[u8]| sealwax_infrastructure::fuzz::backup(data));
