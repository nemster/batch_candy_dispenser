use scrypto::prelude::*;

#[derive(ScryptoSbor, ScryptoEvent)]
struct BatchDckslapDepositEvent {
    account: Global<Account>,
    choice: u16,
    deposited_amount: u8,
}

#[blueprint]
#[events(
    BatchDckslapDepositEvent,
)]
mod batch_candy_dispenser {
    enable_method_auth! {
        methods {
            batch_deposit_dckslap => PUBLIC;
            update_settings => restrict_to: [OWNER];
            withdraw_reddicks => restrict_to: [OWNER];
        }
    }

    struct BatchCandyDispenser {
        dckslap_vault: Vault,
        reddicks_vault: Vault,
        dckslap_per_batch: u8,
        reddicks_fee_amount: Decimal,
        xrd_fee_amount: Decimal,
        bot_account: Global<Account>,
    }

    impl BatchCandyDispenser {
        pub fn new(
            dckslap_per_batch: u8,
            reddicks_fee_amount: Decimal,
            xrd_fee_amount: Decimal,
            owner_badge_address: ResourceAddress,
            dckslap_address: ResourceAddress,
            reddicks_address: ResourceAddress,
            bot_account: Global<Account>,
        ) -> Global<BatchCandyDispenser> {
            assert!(
                reddicks_fee_amount >= Decimal::ZERO,
                "reddicks_fee_amount can't be a negative number"
            );
            assert!(
                xrd_fee_amount >= Decimal::ZERO,
                "xrd_fee_amount can't be a negative number"
            );

            Self {
                dckslap_vault: Vault::new(dckslap_address),
                reddicks_vault: Vault::new(reddicks_address),
                dckslap_per_batch: dckslap_per_batch,
                reddicks_fee_amount: reddicks_fee_amount,
                xrd_fee_amount: xrd_fee_amount,
                bot_account: bot_account,
            }
            .instantiate()
            .prepare_to_globalize(OwnerRole::Updatable(rule!(require(owner_badge_address))))
            .globalize()
        }

        pub fn batch_deposit_dckslap(
            &mut self,
            mut dckslap_bucket: Bucket,
            mut reddicks_fee_bucket: Bucket,
            mut xrd_fee_bucket: Bucket,
            account: Global<Account>,
            choice: u16,
        ) -> (
            Bucket,
            Bucket,
            Bucket,
        ) {
            Runtime::assert_access_rule(account.get_owner_role().rule);

            assert!(
                choice > 0,
                "Wrong choice"
            );
            assert!(
                xrd_fee_bucket.resource_address() == XRD,
                "Wrong coin received instead of XRD"
            );

            self.dckslap_vault.put(
                dckslap_bucket.take(self.dckslap_per_batch)
            );

            self.reddicks_vault.put(
                reddicks_fee_bucket.take(self.reddicks_fee_amount)
            );

            self.bot_account.try_deposit_or_abort(
                reddicks_fee_bucket.take(self.xrd_fee_amount),
                None,
            );

            Runtime::emit_event(
                BatchDckslapDepositEvent {
                    account: account,
                    choice: choice,
                    deposited_amount: self.dckslap_per_batch,
                }
            );

            (
                dckslap_bucket,
                reddicks_fee_bucket,
                xrd_fee_bucket,
            )
        }
 
        pub fn update_settings(
            &mut self,
            dckslap_per_batch: u8,
            reddicks_fee_amount: Decimal,
            xrd_fee_amount: Decimal,
            bot_account: Global<Account>,
        ) {
            assert!(
                reddicks_fee_amount >= Decimal::ZERO,
                "reddicks_fee_amount can't be a negative number"
            );
            assert!(
                xrd_fee_amount >= Decimal::ZERO,
                "xrd_fee_amount can't be a negative number"
            );

            self.dckslap_per_batch = dckslap_per_batch;
            self.reddicks_fee_amount = reddicks_fee_amount;
            self.xrd_fee_amount = xrd_fee_amount;
        }

        pub fn withdraw_reddicks(&mut self) -> Bucket {
            self.reddicks_vault.take_all()
        }
    }
}
