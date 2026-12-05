use std::{fs, io, path::Path};
use v4l::control::{Flags, Type, Value};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Camera {
    pub path: String,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    Integer { min: i64, max: i64, step: i64 },
    Boolean,
    Menu(Vec<(i64, String)>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Control {
    pub id: u32,
    pub name: String,
    pub kind: Kind,
    pub value: Option<i64>,
    pub writable: bool,
}

pub trait Backend {
    fn cameras(&self) -> io::Result<Vec<Camera>>;
    fn controls(&self, path: &str) -> io::Result<Vec<Control>>;
    fn set(&self, path: &str, control: &Control, value: i64) -> io::Result<()>;
}

pub struct V4lBackend;

fn video_node(name: &str) -> bool {
    name.strip_prefix("video")
        .is_some_and(|suffix| !suffix.is_empty() && suffix.bytes().all(|c| c.is_ascii_digit()))
}

impl Backend for V4lBackend {
    fn cameras(&self) -> io::Result<Vec<Camera>> {
        let mut cameras = Vec::new();
        for entry in fs::read_dir("/dev")? {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().into_owned();
            if !video_node(&name) {
                continue;
            }
            let label =
                fs::read_to_string(Path::new("/sys/class/video4linux").join(&name).join("name"))
                    .map(|s| s.trim().to_owned())
                    .unwrap_or_else(|_| "Video device".into());
            cameras.push(Camera {
                path: entry.path().to_string_lossy().into_owned(),
                name: label,
            });
        }
        cameras.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(cameras)
    }

    fn controls(&self, path: &str) -> io::Result<Vec<Control>> {
        let device = v4l::Device::with_path(path)?;
        let descriptions = match device.query_controls() {
            Ok(controls) => controls,
            Err(error) if error.kind() == io::ErrorKind::InvalidInput => return Ok(Vec::new()),
            Err(error) => return Err(error),
        };
        Ok(descriptions
            .into_iter()
            .filter_map(|description| {
                if description
                    .flags
                    .intersects(Flags::DISABLED | Flags::WRITE_ONLY)
                {
                    return None;
                }
                let kind = match description.typ {
                    Type::Integer | Type::Integer64 => Kind::Integer {
                        min: description.minimum,
                        max: description.maximum,
                        step: i64::try_from(description.step).ok()?.max(1),
                    },
                    Type::Boolean => Kind::Boolean,
                    Type::Menu => Kind::Menu(
                        description
                            .items?
                            .into_iter()
                            .map(|(value, item)| (i64::from(value), item.to_string()))
                            .collect(),
                    ),
                    _ => return None,
                };
                let value =
                    device
                        .control(description.id)
                        .ok()
                        .and_then(|control| match control.value {
                            Value::Integer(value) => Some(value),
                            Value::Boolean(value) => Some(i64::from(value)),
                            _ => None,
                        });
                Some(Control {
                    id: description.id,
                    name: description.name,
                    kind,
                    value,
                    writable: !description
                        .flags
                        .intersects(Flags::READ_ONLY | Flags::INACTIVE | Flags::GRABBED),
                })
            })
            .collect())
    }

    fn set(&self, path: &str, control: &Control, value: i64) -> io::Result<()> {
        if !valid_value(control, value) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Invalid or unavailable control value",
            ));
        }
        let value = match control.kind {
            Kind::Boolean => Value::Boolean(value != 0),
            _ => Value::Integer(value),
        };
        v4l::Device::with_path(path)?.set_control(v4l::Control {
            id: control.id,
            value,
        })
    }
}

fn valid_value(control: &Control, value: i64) -> bool {
    control.writable
        && control.value.is_some()
        && match &control.kind {
            Kind::Integer { min, max, step } => {
                value >= *min
                    && value <= *max
                    && *step > 0
                    && (i128::from(value) - i128::from(*min)) % i128::from(*step) == 0
            }
            Kind::Boolean => value == 0 || value == 1,
            Kind::Menu(items) => items.iter().any(|(item, _)| *item == value),
        }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_actual_video_node_names_are_selected() {
        assert!(video_node("video0"));
        assert!(video_node("video123"));
        assert!(!video_node("video"));
        assert!(!video_node("video0-extra"));
        assert!(!video_node("radio0"));
    }

    #[test]
    fn validates_control_ranges_steps_and_availability() {
        let mut control = Control {
            id: 1,
            name: "Sharpness".into(),
            kind: Kind::Integer {
                min: -2,
                max: 10,
                step: 3,
            },
            value: Some(1),
            writable: true,
        };
        assert!(valid_value(&control, -2));
        assert!(valid_value(&control, 10));
        assert!(!valid_value(&control, 2));
        assert!(!valid_value(&control, 13));
        control.writable = false;
        assert!(!valid_value(&control, 1));
        control.writable = true;
        control.value = None;
        assert!(!valid_value(&control, 1));
    }

    #[test]
    fn validates_sparse_menus_and_booleans() {
        let mut control = Control {
            id: 2,
            name: "Mode".into(),
            kind: Kind::Menu(vec![(0, "Auto".into()), (3, "Manual".into())]),
            value: Some(0),
            writable: true,
        };
        assert!(valid_value(&control, 3));
        assert!(!valid_value(&control, 1));
        control.kind = Kind::Boolean;
        assert!(valid_value(&control, 1));
        assert!(!valid_value(&control, 2));
    }
}
