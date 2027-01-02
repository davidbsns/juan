use juan_bytecode::{Instruction, Opcode, error::InstructionError};
use proptest::prelude::*;

proptest! {
    #[test]
    fn instruction_stream_round_trips_without_consuming_the_suffix(
        value in any::<u64>(),
        function in any::<u32>(),
        arguments in any::<u32>(),
        suffix in prop::collection::vec(any::<u8>(), 0..32),
    ) {
        let stream = [
            Instruction::PushI8 { value: value as i8 },
            Instruction::PushI16 { value: value as i16 },
            Instruction::PushI32 { value: value as i32 },
            Instruction::PushI64 { value: value as i64 },
            Instruction::PushU8 { value: value as u8 },
            Instruction::PushU16 { value: value as u16 },
            Instruction::PushU32 { value: value as u32 },
            Instruction::PushU64 { value },
            Instruction::Call { function, arguments },
            Instruction::Return {},
        ];
        let mut bytes = Vec::new();
        for instruction in stream {
            instruction.encode(&mut bytes);
        }
        bytes.extend_from_slice(&suffix);
        let mut input = bytes.as_slice();
        for expected in stream {
            prop_assert_eq!(Instruction::decode(&mut input).unwrap(), expected);
        }
        prop_assert_eq!(input, suffix.as_slice());
    }

    #[test]
    fn arbitrary_bytes_decode_one_instruction_or_leave_input_untouched(
        bytes in prop::collection::vec(any::<u8>(), 0..32),
    ) {
        let mut input = bytes.as_slice();
        match Instruction::decode(&mut input) {
            Ok(instruction) => {
                let size = instruction.opcode().size();
                let mut encoded = Vec::new();
                instruction.encode(&mut encoded);
                prop_assert_eq!(encoded.as_slice(), &bytes[..size]);
                prop_assert_eq!(input, &bytes[size..]);
            }
            Err(error) => {
                prop_assert_eq!(input, bytes.as_slice());
                match error {
                    InstructionError::InvalidOpcode(byte) => {
                        prop_assert_eq!(bytes.first(), Some(&byte));
                        prop_assert!(Opcode::try_from(byte).is_err());
                    }
                    InstructionError::UnexpectedEnd => {
                        if let Some(&byte) = bytes.first() {
                            prop_assert!(bytes.len() < Opcode::try_from(byte).unwrap().size());
                        }
                    }
                }
            }
        }
    }
}
