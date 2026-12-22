use super::Migration;

pub static PRODUCT: [Migration; 2] = [
    Migration {
        version: 1,
        name: "initial",
        sql: include_str!("../../migrations/0001_initial.sql"),
    },
    Migration {
        version: 2,
        name: "collections",
        sql: include_str!("../../migrations/0002_collections.sql"),
    },
];
