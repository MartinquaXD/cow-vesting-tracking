use alloy::primitives::Address;
use alloy::primitives::address;
use alloy::sol;

sol! {
    #[sol(rpc)]
    /// Virtual (i.e. non-tradeable) version of the CoW token. Original team allocations
    /// were issued as vCoW tokens and can be queried here.
    contract VCOW {
        function cumulativeVestedBalance(address) public returns (uint256);
    }
}
pub(crate) const VCOW_ADDRESS: Address = address!("0xD057B63f5E69CF1B929b356b579Cba08D7688048");

sol! {
    #[sol(rpc)]
    /// Module to manage vesting schedules of the tradeable CoW token. Since the original
    /// vCoW team allocation can not be adjusted "token raises" were issued using this module.
    contract CowVestingModule {
        struct VestingPosition {
            uint96 totalAmount;
            uint96 claimedAmount;
            uint32 start;
            uint32 duration;
        }

        mapping(address => VestingPosition) public allocation;
        function claimableCow(address) returns (uint256);
    }
}
pub(crate) const COW_VESTING_MODULE_ADDRESS: Address =
    address!("0x582A254713b65c140840ade25A692fBe2610682d");
