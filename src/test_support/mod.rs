mod fake_connector;
mod fake_transport;

pub(crate) use fake_connector::FakeConnector;
pub(crate) use fake_transport::FakeTransport;

pub(crate) const AWAKE_STATUS: &str =
    "2101010200000101010178000001011500000000017f2100000143000000001e00030000";
pub(crate) const FIRMWARE_6_0_4_11: &str = "0b04000600000000";
pub(crate) const SLEEPING_STATUS: &str =
    "2101010200000101010378000001011500000000017f2100000143000000001e00030000";

pub(crate) fn hex(text: &str) -> Vec<u8> {
    (0..text.len())
        .step_by(2)
        .map(|index| {
            u8::from_str_radix(&text[index..index + 2], 16).expect("test vectors are valid hex")
        })
        .collect()
}
