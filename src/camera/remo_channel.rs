use std::thread;
use std::time::{Duration, Instant};

use super::camera_error::CameraError;
use super::control_bus::ControlBus;
use crate::proto::wire::{EXTENSION_UNIT_PAYLOAD_LENGTH, EXTENSION_UNIT_SELECTOR_REMO};
use crate::proto::{FrameKind, ProtoError, RemoFrame, UnitKind, UvcGet, remo_query};
use crate::usb::ControlTransport;

const QUERY_ATTEMPTS: usize = 3;
const REPLY_POLL: Duration = Duration::from_millis(5);
const REPLY_WAIT: Duration = Duration::from_millis(150);

#[derive(Default)]
pub(crate) struct RemoChannel {
    sequence: u16,
}

impl RemoChannel {
    pub(crate) fn next_sequence(&mut self) -> u16 {
        let sequence = self.sequence;
        self.sequence = self.sequence.wrapping_add(1);
        sequence
    }

    pub(crate) fn query<T: ControlTransport>(
        &mut self,
        bus: &ControlBus<T>,
        command: u16,
        destination: u8,
    ) -> Result<RemoFrame, CameraError> {
        let address = bus.address(EXTENSION_UNIT_SELECTOR_REMO, UnitKind::Extension)?;
        for _ in 0..QUERY_ATTEMPTS {
            let sequence = self.next_sequence();
            bus.set(address, &remo_query(command, destination, sequence)?)?;
            let sent = Instant::now();
            while sent.elapsed() < REPLY_WAIT {
                let mut raw = [0u8; EXTENSION_UNIT_PAYLOAD_LENGTH];
                let length = bus.get(address, &mut raw, UvcGet::Current)?;
                if let Ok(reply) = RemoFrame::decode(&raw[..length])
                    && reply.kind == FrameKind::Response
                    && reply.sequence == sequence
                    && reply.command == command
                {
                    return Ok(reply);
                }
                thread::sleep(REPLY_POLL);
            }
        }
        Err(ProtoError::UnexpectedReply.into())
    }
}

#[cfg(test)]
mod tests {
    use super::RemoChannel;
    use crate::camera::control_bus::ControlBus;
    use crate::proto::wire::{REMO_ADDRESS_SYSTEM, REMO_FIRMWARE_VERSION};
    use crate::test_support::FakeTransport;

    #[test]
    fn numbers_every_frame_and_wraps_around() {
        let mut channel = RemoChannel { sequence: u16::MAX };
        assert_eq!(channel.next_sequence(), u16::MAX);
        assert_eq!(channel.next_sequence(), 0);
    }

    #[test]
    fn returns_the_reply_that_matches_the_query() {
        let transport = FakeTransport::default().with_reply(REMO_FIRMWARE_VERSION, vec![1, 2, 3]);
        let bus = ControlBus::new(transport);
        let reply = RemoChannel::default()
            .query(&bus, REMO_FIRMWARE_VERSION, REMO_ADDRESS_SYSTEM)
            .expect("the fake answers this command");
        assert_eq!(reply.payload, vec![1, 2, 3]);
    }

    #[test]
    fn gives_up_when_the_camera_never_answers() {
        let bus = ControlBus::new(FakeTransport::default());
        assert!(
            RemoChannel::default()
                .query(&bus, REMO_FIRMWARE_VERSION, REMO_ADDRESS_SYSTEM)
                .is_err()
        );
    }
}
