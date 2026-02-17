# BatchCandyDispenser

`BatchCandyDispenser` is a blueprint that complements `CandyDispenser` allowing users to deposit multiple DCKSLAPs in one go.  
Batch deposits require REDDICKS and XRD fees to be paid.  The REDDICKS are deposited in the component itself (the owner can withdraw them), while the XRD are deposited in the bot account to help it pay transaction fees.  
Upon a successful batch deposit a `BatchDckslapDepositEvent` is emitted; this event has the same contents as the `DckslapDepositedEvent` from the `CandyDispenser`. 

## `new`
Use this function to instatiate a new `BatchCandyDispenser` component.  

```
CALL_FUNCTION
    Address("<PACKAGE_ADDRESS>")
    "BatchCandyDispenser"
    "new"
    <DCKSLAP_PER_BATCH>u8
    Decimal("<REDDICKS_FEE_AMOUNT>")
    Decimal("<XRD_FEE_AMOUNT>")
    Address("<OWNER_BADGE_ADDRESS>")
    Address("<DCKSLAP_ADDRESS>")
    Address("<REDDICKS_ADDRESS>")
    Address("<BOT_ACCOUNT>")
;
```

`<PACKAGE_ADDRESS>`: address of the package containing the `BatchCandyDispenser` blueprint.  
`<DCKSLAP_PER_BATCH>`: how many DCKSLAPs can be deposited in a single operation.  
`<REDDICKS_FEE_AMOUNT>`: the amount of REDDICKS to pay to make a deposit.  
`<XRD_FEE_AMOUNT>`: the XRD amount to pay to make a deposit.  
`<OWNER_BADGE_ADDRESS>`: the resource address of the owner badge.  
`<DCKSLAP_ADDRESS>`: resource address of the coin users will deposit to get an eventual reward.  
`<REDDICKS_ADDRESS>`: REDDICKS resource address.  
`<BOT_ACCOUNT>`: account address to send the XRD to.  

## `batch_deposit_dckslap`
A user can deposit `<DCKSLAP_PER_BATCH>` DCKSLAPs by invoking this method.  

```
CALL_METHOD
    Address("<ACCOUNT_ADDRESS>")
    "withdraw"
    Address("<DCKSLAP_ADDRESS>")
    Decimal("<DCKSLAP_PER_BATCH>")
;
TAKE_ALL_FROM_WORKTOP
    Address("<DCKSLAP_ADDRESS>")
    Bucket("dckslap")
;
CALL_METHOD
    Address("<ACCOUNT_ADDRESS>")
    "withdraw"
    Address("<REDDICKS_ADDRESS>")
    Decimal("<REDDICKS_FEE_AMOUNT>")
;
TAKE_ALL_FROM_WORKTOP
    Address("<REDDICKS_ADDRESS>")
    Bucket("reddicks")
;
CALL_METHOD
    Address("<ACCOUNT_ADDRESS>")
    "withdraw"
    Address("<XRD_ADDRESS>")
    Decimal("<XRD_FEE_AMOUNT>")
;
TAKE_ALL_FROM_WORKTOP
    Address("<XRD_ADDRESS>")
    Bucket("xrd")
;
CALL_METHOD
    Address("<COMPONENT_ADDRESS>")
    "batch_deposit_dckslap"
    Bucket("dckslap")
    Bucket("reddicks")
    Bucket("xrd")
    Address("<ACCOUNT_ADDRESS>")
    <choice>u16
;
CALL_METHOD
    Address("<ACCOUNT_ADDRESS>")
    "deposit_batch"
    Expression("ENTIRE_WORKTOP")
;
```

`<ACCOUNT_ADDRESS>`: account address of the depositing user.  
`<DCKSLAP_ADDRESS>`: resource address of the coin to deposit.  
`<DCKSLAP_PER_BATCH>`: how many DCKSLAPs can be deposited in a single operation.  
`<REDDICKS_ADDRESS>`: REDDICKS resource address.  
`<REDDICKS_FEE_AMOUNT>`: the amount of REDDICKS to pay to make a deposit.  
`<XRD_ADDRESS>`: XRD resource address.  
`<XRD_FEE_AMOUNT>`: the XRD amount to pay to make a deposit.  
`<COMPONENT_ADDRESS>`: the component created by the `new` function.  
`<CHOICE>`: choice made by the user [1 - 65535].  

This method emits a `BatchDckslapDepositEvent` which must be intercepted by a bot that will trigger the rewards distribution.  

## `update_settings`
The owner can invoke this method to update component's settings.  

```
CALL_METHOD
    Address("<ACCOUNT_ADDRESS>")
    "create_proof_of_amount"
    Address("<OWNER_BADGE_ADDRESS>")
    Decimal("1")
;
CALL_METHOD
    Address("<COMPONENT_ADDRESS>")
    "update_settings"
    <DCKSLAP_PER_BATCH>u8
    Decimal("<REDDICKS_FEE_AMOUNT>")
    Decimal("<XRD_FEE_AMOUNT>")
    Address("<BOT_ACCOUNT>")
;
```

`<ACCOUNT_ADDRESS>`: address of the owner account.  
`<OWNER_BADGE_ADDRESS>`: the resource address of the owner badge.  
`<COMPONENT_ADDRESS>`: the component created by the `new` function.  
`<DCKSLAP_PER_BATCH>`: how many DCKSLAPs can be deposited in a single operation.  
`<REDDICKS_FEE_AMOUNT>`: the amount of REDDICKS to pay to make a deposit.  
`<XRD_FEE_AMOUNT>`: the XRD amount to pay to make a deposit.  
`<OWNER_BADGE_ADDRESS>`: the resource address of the owner badge.  
`<BOT_ACCOUNT>`: account address to send the XRD to.  

## `withdraw_reddicks`
The owner can invoke this method to get the REDDICKS deposited by the users.  

```
CALL_METHOD
    Address("<ACCOUNT_ADDRESS>")
    "create_proof_of_amount"
    Address("<OWNER_BADGE_ADDRESS>")
    Decimal("1")
;
CALL_METHOD
    Address("<COMPONENT_ADDRESS>")
    "withdraw_reddicks"
;
CALL_METHOD
    Address("<ACCOUNT_ADDRESS>")
    "deposit_batch"
    Expression("ENTIRE_WORKTOP")
;
```

`<ACCOUNT_ADDRESS>`: address of the owner account.  
`<OWNER_BADGE_ADDRESS>`: the resource address of the owner badge.  
`<COMPONENT_ADDRESS>`: the component created by the `new` function.  
