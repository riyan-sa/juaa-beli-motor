#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short,
    Env, String, Symbol, Vec,
};

// =======================
// STRUCT MOTOR
// =======================
#[contracttype]
#[derive(Clone, Debug)]
pub struct Motor {
    id: u64,
    nama_motor: String,
    merek: String,
    harga: u64,
    terjual: bool,
}

// =======================
// STORAGE KEY
// =======================
const MOTOR_DATA: Symbol = symbol_short!("MOTOR_DB");
const MOTOR_ID_COUNTER: Symbol = symbol_short!("MOTOR_ID");

// =======================
// CONTRACT
// =======================
#[contract]
pub struct MotorMarketplaceContract;

#[contractimpl]
impl MotorMarketplaceContract {

    // =======================
    // CREATE (Tambah Motor)
    // =======================
    pub fn tambah_motor(
        env: Env,
        nama_motor: String,
        merek: String,
        harga: u64,
    ) -> String {

        let mut motors: Vec<Motor> = env.storage()
            .instance()
            .get(&MOTOR_DATA)
            .unwrap_or(Vec::new(&env));

        // ambil id terakhir
        let mut last_id: u64 = env.storage()
            .instance()
            .get(&MOTOR_ID_COUNTER)
            .unwrap_or(0);

        last_id += 1;

        let motor = Motor {
            id: last_id,
            nama_motor,
            merek,
            harga,
            terjual: false,
        };

        motors.push_back(motor);

        // simpan data
        env.storage().instance().set(&MOTOR_DATA, &motors);
        env.storage().instance().set(&MOTOR_ID_COUNTER, &last_id);

        String::from_str(&env, "Motor berhasil ditambahkan")
    }

    // =======================
    // READ ALL
    // =======================
    pub fn get_motors(env: Env) -> Vec<Motor> {
        env.storage()
            .instance()
            .get(&MOTOR_DATA)
            .unwrap_or(Vec::new(&env))
    }

    // =======================
    // READ BY ID
    // =======================
    pub fn get_motor_by_id(env: Env, id: u64) -> Option<Motor> {
        let motors: Vec<Motor> = env.storage()
            .instance()
            .get(&MOTOR_DATA)
            .unwrap_or(Vec::new(&env));

        for i in 0..motors.len() {
            let motor = motors.get(i).unwrap();
            if motor.id == id {
                return Some(motor);
            }
        }

        None
    }

    // =======================
    // UPDATE
    // =======================
    pub fn update_motor(
        env: Env,
        id: u64,
        nama_motor: String,
        merek: String,
        harga: u64,
    ) -> String {

        let mut motors: Vec<Motor> = env.storage()
            .instance()
            .get(&MOTOR_DATA)
            .unwrap_or(Vec::new(&env));

        for i in 0..motors.len() {
            let mut motor = motors.get(i).unwrap();

            if motor.id == id {
                motor.nama_motor = nama_motor;
                motor.merek = merek;
                motor.harga = harga;

                motors.set(i, motor);

                env.storage().instance().set(&MOTOR_DATA, &motors);

                return String::from_str(&env, "Motor berhasil diupdate");
            }
        }

        String::from_str(&env, "Motor tidak ditemukan")
    }

    // =======================
    // DELETE
    // =======================
    pub fn hapus_motor(env: Env, id: u64) -> String {

        let mut motors: Vec<Motor> = env.storage()
            .instance()
            .get(&MOTOR_DATA)
            .unwrap_or(Vec::new(&env));

        for i in 0..motors.len() {
            if motors.get(i).unwrap().id == id {
                motors.remove(i);

                env.storage().instance().set(&MOTOR_DATA, &motors);

                return String::from_str(&env, "Motor berhasil dihapus");
            }
        }

        String::from_str(&env, "Motor tidak ditemukan")
    }

    // =======================
    // BELI MOTOR
    // =======================
    pub fn beli_motor(env: Env, id: u64) -> String {

        let mut motors: Vec<Motor> = env.storage()
            .instance()
            .get(&MOTOR_DATA)
            .unwrap_or(Vec::new(&env));

        for i in 0..motors.len() {
            let mut motor = motors.get(i).unwrap();

            if motor.id == id {

                if motor.terjual {
                    return String::from_str(&env, "Motor sudah terjual");
                }

                motor.terjual = true;

                motors.set(i, motor);
                env.storage().instance().set(&MOTOR_DATA, &motors);

                return String::from_str(&env, "Motor berhasil dibeli");
            }
        }

        String::from_str(&env, "Motor tidak ditemukan")
    }
}

mod test;