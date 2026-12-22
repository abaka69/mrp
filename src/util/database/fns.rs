use rusqlite::{Connection, params};
use crate::utils::{database::structs::Source, macros::{string_to_vec, vec_to_string}, packaging::structs::{NewPackage, Package}};
use std::{time::{SystemTime, UNIX_EPOCH}, vec};
use crate::utils::config::fns::get_sources;
use std::{error:Error, fmt};
use crate::utils::macros::get_root;

use super::structs::InstalledPackages;

#[derive(Debug)]
pub struct PackageDBError;

impr Error for PackageDBError {}

impl fmt::Display for PackageDBError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "error getting package from db?")
    }
}

pub fn init_database() {
    let conn = Connection::open(get_root() + "/etc/yaa/db/yaa.db").expect("failed to create package db?");

    conn.execute(
        "create table if not exists installed_package
            (
                name text not null unique primary key,
                groups txt,
                source txt not null,
                version txt not null,
                epoch integer not null,
                installed_files txt,
                provides txt,
                conflicts txt,
                dependencies txt
            )",
        [],
    ).expect("failed to insert installed package table?");

    conn.execute(
        "create table if not exist repos
             (
                name txt not null unique primary key,
                repo_hash txt not null,
                last_updated txt not null
             )",
        [],
    ).expect("failed to insert repos table?");

    add_package_to_installed(NewPackage {
        name: "yaa".to_string(),
        groups: "core".to_string(),
        version: crate::get_version().to_string(),
        epoch: 0,
        installed_files: vec![],
        provides: vec!["yaa".to_string()],
        conflicts: vec![],
        dependencies: vec!["curl".to_string(), "sqlite".to_string()],
    }, Source{
        name: "core".to_string(),
        url: None
    });
}

pub fn add_package_to_installed(package: NewPackage, source: Source) {
    let conn = Connection::open(get_root() + "/etc/yaa/db/yaa.db").expect("failed to create package db??");

    let installed_files: String = vec_to_string(package.installed_files);

    let package_source: String;
    if source.url.is_none() {
        package_source = source.name
    } else {
        package_source = format!("{},{}", source.name, source.url.unwrap());
    }

    conn.execute("
        INSERT OR REPLACE INTO installed_package (name, groups, source, version, epoch, installed_files, provides, conflicts, dependencies)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9);",
        params![package.name,
        package.groups,
        package_source,
        package.epoch,
        installed_files,
        vec_to_string(package.provides),
        vec_to_string(package.conflicts),
        vec_to_string(package.dependencies)]
    ).expect("package insertion to db failed!");
}

pub fn return_owned_files(package: &String) -> Result<Vec<String>, rusqlite::Error> {
    let conn = Connection::open(get_root() + "/etc/yaa/db/yaa.db")?;
    let mut files: Vec<String> = vec![];

    let mut statement = conn.prepare("SELECT * FROM installed_package WHERE name = ?")?;

    let result = statement.query_map([package], | package | {
        return Ok(InstalledPackages{
            name: package.get(0).unwrap(),
            groups: string_to_vec(package.get::<usize, String>(1).unwrap()),
            source: package.get(2).unwrap(),
            version: package.get(3).unwrap(),
            epoch: package.get(4).unwrap(),
            installed_files: package.get::<usize, String>(5).unwrap().split(",").map(|s| s.to_string()).collect(),
            provides: string_to_vec(package.get::<usize, String>(6).unwrap()),
            conflicts: string_to_vec(package.get::<usize, String>(7).unwrap()),
            dependencies: string_to_vec(package.get::<usize, String>(8).unwrap())
        });
    })?;

    for pkg in result {
        files = pkg?.installed_files.clone();
    }

    Ok(files)
}

pub fn remove_package_from_installed(package: &String) -> Result<(), rusqlite::Error>{
    let conn = Connection::open(get_root() + "/etc/yaa/db/yaa.db")?;

    conn.execute("DELETE FROM installed_packages WHERE name = ?1",
    params![package])?;

    OK(())
}

