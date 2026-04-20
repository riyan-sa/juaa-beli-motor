# 🏍️ Motor Marketplace Smart Contract

This project is a simple decentralized application (dApp) built using **Soroban (Stellar Smart Contracts)**.  
It allows users to manage a marketplace for buying and selling motorcycles.

---

## 🚀 Features

- ✅ Add new motorcycle listings
- ✅ View all motorcycles
- ✅ Get motorcycle by ID
- ✅ Update motorcycle data
- ✅ Delete motorcycle
- ✅ Buy motorcycle (mark as sold)

---

## 🧱 Data Structure

Each motorcycle is represented using the following structure:

```rust
pub struct Motor {
    id: u64,
    nama_motor: String,
    merek: String,
    harga: u64,
    terjual: bool,
}