//! `SpotSolution` のファイル I/O と整合性検証。

use std::fs;
use std::io;
use std::path::Path;

use prost::Message;

use crate::encode::strategies_checksum;
use crate::proto::SpotSolution;

/// `SpotSolution` を protobuf バイト列にエンコードしてファイルへ書き出す。
pub fn write_spot_solution(solution: &SpotSolution, path: &Path) -> io::Result<()> {
    let mut buf = Vec::with_capacity(solution.encoded_len());
    solution
        .encode(&mut buf)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    fs::write(path, buf)
}

/// ファイルから `SpotSolution` を読み込む。
pub fn read_spot_solution(path: &Path) -> io::Result<SpotSolution> {
    let bytes = fs::read(path)?;
    SpotSolution::decode(bytes.as_slice())
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

/// 読み戻した `SpotSolution` の `meta.checksum` が strategies と一致するか検証する。
pub fn verify_checksum(solution: &SpotSolution) -> bool {
    let computed = strategies_checksum(&solution.strategies);
    match solution.meta.as_ref() {
        Some(m) => m.checksum == computed,
        None => false,
    }
}
