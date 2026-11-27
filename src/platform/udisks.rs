//! UDisks2 on the system bus: the file systems a user mounts and ejects.
//! https://storaged.org/doc/udisks2-api/latest/

use std::collections::HashMap;
use std::os::unix::ffi::OsStringExt;
use std::path::{Path, PathBuf};

use zbus::blocking::Connection;
use zbus::blocking::fdo::ObjectManagerProxy;
use zbus::fdo::ManagedObjects;
use zbus::names::OwnedInterfaceName;
use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};

use crate::platform::Volume;

const BUS: &str = "org.freedesktop.UDisks2";
const BLOCK: &str = "org.freedesktop.UDisks2.Block";
const FILESYSTEM: &str = "org.freedesktop.UDisks2.Filesystem";
const DRIVE: &str = "org.freedesktop.UDisks2.Drive";

type Interfaces = HashMap<OwnedInterfaceName, HashMap<String, OwnedValue>>;

fn get<T: TryFrom<OwnedValue>>(interfaces: &Interfaces, interface: &str, key: &str) -> Option<T> {
    let (_, properties) = interfaces
        .iter()
        .find(|(name, _)| name.as_str() == interface)?;
    T::try_from(properties.get(key)?.try_clone().ok()?).ok()
}

fn objects(connection: &Connection) -> zbus::Result<ManagedObjects> {
    let manager = ObjectManagerProxy::builder(connection)
        .destination(BUS)?
        .path("/org/freedesktop/UDisks2")?
        .build()?;
    Ok(manager.get_managed_objects()?)
}

/// `Filesystem.MountPoints` (`aay`); the daemon ends each path with a NUL.
fn mount_points(interfaces: &Interfaces) -> Option<Vec<PathBuf>> {
    let points: Vec<Vec<u8>> = get(interfaces, FILESYSTEM, "MountPoints")?;
    Some(
        points
            .into_iter()
            .map(|mut bytes| {
                if bytes.last() == Some(&0) {
                    bytes.pop();
                }
                PathBuf::from(std::ffi::OsString::from_vec(bytes))
            })
            .collect(),
    )
}

/// Every block with a file system, unless `HintIgnore`; a `HintSystem` one (an internal disk) only when it is
/// mounted where `shown` accepts. `name` names a volume from its mount point, `unnamed` from its size.
pub fn volumes(
    shown: impl Fn(&Path) -> bool,
    name: impl Fn(&Path) -> String,
    unnamed: impl Fn(u64) -> String,
) -> zbus::Result<Vec<Volume>> {
    let objects = objects(&Connection::system()?)?;
    Ok(objects
        .iter()
        .filter_map(|(object, interfaces)| {
            let points = mount_points(interfaces)?;
            let flag = |key| get(interfaces, BLOCK, key).unwrap_or(false);
            if flag("HintIgnore")
                || (flag("HintSystem") && !points.iter().any(|point| shown(point)))
            {
                return None;
            }
            let drive = get::<OwnedObjectPath>(interfaces, BLOCK, "Drive")
                .and_then(|drive| objects.get(&drive));
            let drive_flag = |key| {
                drive
                    .and_then(|drive| get(drive, DRIVE, key))
                    .unwrap_or(false)
            };
            let label = ["HintName", "IdLabel"]
                .into_iter()
                .filter_map(|key| get::<String>(interfaces, BLOCK, key))
                .find(|label| !label.is_empty());
            Some(Volume {
                name: label
                    .or_else(|| points.first().map(|point| name(point)))
                    .unwrap_or_else(|| unnamed(get(interfaces, BLOCK, "Size").unwrap_or(0))),
                path: points.first().cloned(),
                ejectable: drive_flag("Ejectable") || drive_flag("CanPowerOff"),
                id: object.to_string(),
            })
        })
        .collect())
}

/// `Filesystem.Mount`; a polkit agent may ask the user first.
pub fn mount(id: &str) -> zbus::Result<PathBuf> {
    let options: HashMap<&str, Value> = HashMap::new();
    let reply =
        Connection::system()?.call_method(Some(BUS), id, Some(FILESYSTEM), "Mount", &(options,))?;
    Ok(PathBuf::from(reply.body().deserialize::<String>()?))
}

/// Unmounts every file system of the volume's drive, then powers the drive off (a USB stick) or ejects it (a disc).
pub fn eject(id: &str) -> zbus::Result<()> {
    let connection = Connection::system()?;
    let objects = objects(&connection)?;
    let drive_of = |interfaces: &Interfaces| get::<OwnedObjectPath>(interfaces, BLOCK, "Drive");
    let drive = objects
        .iter()
        .find(|(object, _)| object.as_str() == id)
        .and_then(|(_, interfaces)| drive_of(interfaces))
        .filter(|drive| drive.as_str() != "/")
        .ok_or_else(|| zbus::Error::Failure(format!("{id} has no drive")))?;
    let options: HashMap<&str, Value> = HashMap::new();
    for (object, interfaces) in &objects {
        let mounted = mount_points(interfaces).is_some_and(|points| !points.is_empty());
        if mounted && drive_of(interfaces).as_ref() == Some(&drive) {
            connection.call_method(
                Some(BUS),
                object.as_str(),
                Some(FILESYSTEM),
                "Unmount",
                &(&options,),
            )?;
        }
    }
    let flag = |key| {
        objects
            .get(&drive)
            .and_then(|drive| get(drive, DRIVE, key))
            .unwrap_or(false)
    };
    let method = match (flag("CanPowerOff"), flag("Ejectable")) {
        (true, _) => "PowerOff",
        (false, true) => "Eject",
        (false, false) => return Ok(()),
    };
    connection.call_method(Some(BUS), drive.as_str(), Some(DRIVE), method, &(&options,))?;
    Ok(())
}
