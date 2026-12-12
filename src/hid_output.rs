use sinput_hid::descriptors::{OUTPUT_REPORT_ID, OUTPUT_REPORT_LEN};

const OUTPUT_REPORT_BODY_LEN: usize = OUTPUT_REPORT_LEN - 1;

pub(crate) fn control_output_report<'a>(
    data: &'a [u8],
    framed: &'a mut [u8; OUTPUT_REPORT_LEN],
) -> Option<&'a [u8]> {
    // A body can start with 0x03 (the player LED command). Only the length
    // distinguishes that command byte from a report ID.
    match data.len() {
        OUTPUT_REPORT_LEN if data.first() == Some(&OUTPUT_REPORT_ID) => Some(data),
        OUTPUT_REPORT_BODY_LEN => {
            framed[0] = OUTPUT_REPORT_ID;
            framed[1..].copy_from_slice(data);
            Some(framed)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sinput_hid::{DeviceConfig, OutputCommand, OutputReportStatus, Sinput};

    #[test]
    fn accepts_numbered_feature_request_on_control_pipe() {
        let mut data = [0; OUTPUT_REPORT_LEN];
        data[..2].copy_from_slice(&[0x03, 0x02]);
        let mut framed = [0; OUTPUT_REPORT_LEN];
        let report = control_output_report(&data, &mut framed).unwrap();

        let mut sinput = Sinput::new(DeviceConfig::default(), ());
        assert_eq!(
            sinput.handle_output_report(report),
            Ok(OutputReportStatus::Handled(
                OutputCommand::FeaturesRequested
            ))
        );
        assert_eq!(sinput.generate_input_report()[0], 0x02);
    }

    #[test]
    fn preserves_player_led_command_in_control_body() {
        let mut body = [0; OUTPUT_REPORT_BODY_LEN];
        body[..2].copy_from_slice(&[0x03, 0x01]);
        let mut framed = [0; OUTPUT_REPORT_LEN];
        let report = control_output_report(&body, &mut framed).unwrap();

        assert_eq!(report.len(), OUTPUT_REPORT_LEN);
        assert_eq!(&report[..3], &[0x03, 0x03, 0x01]);
    }

    #[test]
    fn rejects_wrong_report_id_and_lengths() {
        let mut framed = [0; OUTPUT_REPORT_LEN];

        assert!(control_output_report(&[0; OUTPUT_REPORT_LEN], &mut framed).is_none());
        assert!(control_output_report(&[0x03, 0x02], &mut framed).is_none());
        assert!(control_output_report(&[0x03; OUTPUT_REPORT_LEN + 1], &mut framed).is_none());
    }
}
