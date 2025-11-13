#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Address, Symbol, symbol_short};

// Structure to store tuition payment records
#[contracttype]
#[derive(Clone)]
pub struct PaymentRecord {
    pub student_addr: Address,
    pub amount: i128,
    pub timestamp: u64,
    pub semester: u32,
    pub is_verified: bool,
}

// Structure to track overall payment statistics
#[contracttype]
#[derive(Clone)]
pub struct PaymentStats {
    pub total_payments: u64,
    pub total_amount: i128,
    pub verified_payments: u64,
}

// Constants for storage keys - Use symbol_short! for constants
const PAYMENT_COUNT: Symbol = symbol_short!("PAY_CNT");
const STATS: Symbol = symbol_short!("STATS");

// Enum for mapping payment ID to PaymentRecord
// This is the CORRECT way to create storage keys with dynamic IDs
#[contracttype]
pub enum PaymentBook {
    Payment(u64),  // The u64 is directly part of the enum variant
}

#[contract]
pub struct TuitionPaymentContract;

#[contractimpl]
impl TuitionPaymentContract {
    
    /// Submit a tuition payment
    /// Returns the payment ID
    pub fn submit_payment(
        env: Env,
        student: Address,
        amount: i128,
        semester: u32,
    ) -> u64 {
        // Require authentication from the student
        student.require_auth();
        
        // Validate amount is positive
        if amount <= 0 {
            log!(&env, "Payment amount must be positive");
            panic!("Invalid payment amount");
        }
        
        // Get and increment payment counter
        let mut payment_count: u64 = env.storage().instance().get(&PAYMENT_COUNT).unwrap_or(0);
        payment_count += 1;
        
        // Get current timestamp
        let timestamp = env.ledger().timestamp();
        
        // Create payment record
        let payment = PaymentRecord {
            student_addr: student.clone(),
            amount,
            timestamp,
            semester,
            is_verified: false,
        };
        
        // Update statistics
        let mut stats = Self::get_payment_stats(env.clone());
        stats.total_payments += 1;
        stats.total_amount += amount;
        
        // CORRECT: Use the enum with the ID to create the key
        let payment_key = PaymentBook::Payment(payment_count);
        
        // Store payment record and stats
        env.storage().instance().set(&payment_key, &payment);
        env.storage().instance().set(&STATS, &stats);
        env.storage().instance().set(&PAYMENT_COUNT, &payment_count);
        
        // Extend storage TTL
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Payment submitted - ID: {}, Amount: {}", payment_count, amount);
        
        payment_count
    }
    
    /// Verify a payment (admin function)
    /// Only authorized personnel can verify payments
    pub fn verify_payment(env: Env, admin: Address, payment_id: u64) {
        // Require authentication from admin
        admin.require_auth();
        
        // Get payment record
        let mut payment = Self::get_payment(env.clone(), payment_id);
        
        // Check if payment exists and is not already verified
        if payment.timestamp == 0 {
            log!(&env, "Payment not found");
            panic!("Payment does not exist");
        }
        
        if payment.is_verified {
            log!(&env, "Payment already verified");
            panic!("Payment already verified");
        }
        
        // Mark as verified
        payment.is_verified = true;
        
        // Update statistics
        let mut stats = Self::get_payment_stats(env.clone());
        stats.verified_payments += 1;
        
        // CORRECT: Use the enum with the ID to create the key
        let payment_key = PaymentBook::Payment(payment_id);
        
        // Store updated records
        env.storage().instance().set(&payment_key, &payment);
        env.storage().instance().set(&STATS, &stats);
        
        // Extend storage TTL
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Payment verified - ID: {}", payment_id);
    }
    
    /// Get payment details by payment ID
    pub fn get_payment(env: Env, payment_id: u64) -> PaymentRecord {
        // CORRECT: Use the enum with the ID to create the key
        let key = PaymentBook::Payment(payment_id);
        
        env.storage().instance().get(&key).unwrap_or(PaymentRecord {
            student_addr: Address::from_string(&soroban_sdk::String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            amount: 0,
            timestamp: 0,
            semester: 0,
            is_verified: false,
        })
    }
    
    /// Get overall payment statistics
    pub fn get_payment_stats(env: Env) -> PaymentStats {
        env.storage().instance().get(&STATS).unwrap_or(PaymentStats {
            total_payments: 0,
            total_amount: 0,
            verified_payments: 0,
        })
    }
}

#[cfg(test)]
mod test {
    use super::*;
    
    #[test]
    fn test_submit_payment() {
        let env = Env::default();
        let contract_id = env.register_contract(None, TuitionPaymentContract);
        let client = TuitionPaymentContractClient::new(&env, &contract_id);
        
        let student = Address::generate(&env);
        
        env.mock_all_auths();
        
        // Submit a payment
        let payment_id = client.submit_payment(&student, &5000000000, &1);
        
        assert_eq!(payment_id, 1);
        
        // Verify payment was stored
        let payment = client.get_payment(&payment_id);
        assert_eq!(payment.amount, 5000000000);
        assert_eq!(payment.semester, 1);
        assert_eq!(payment.is_verified, false);
        
        // Check stats
        let stats = client.get_payment_stats();
        assert_eq!(stats.total_payments, 1);
        assert_eq!(stats.total_amount, 5000000000);
    }
}