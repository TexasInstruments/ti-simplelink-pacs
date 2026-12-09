#[doc = "Register `CLKENCLR1` writer"]
pub type W = crate::W<Clkenclr1Spec>;
#[doc = "Configure IP clock enable\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hsm {
    #[doc = "1: Clear IP clock enable"]
    ClkClr = 1,
    #[doc = "0: IP clock enable is unchanged"]
    ClkUnchgd = 0,
}
impl From<Hsm> for bool {
    #[inline(always)]
    fn from(variant: Hsm) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `HSM` writer - Configure IP clock enable"]
pub type HsmW<'a, REG> = crate::BitWriter<'a, REG, Hsm>;
impl<'a, REG> HsmW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Clear IP clock enable"]
    #[inline(always)]
    pub fn clk_clr(self) -> &'a mut crate::W<REG> {
        self.variant(Hsm::ClkClr)
    }
    #[doc = "IP clock enable is unchanged"]
    #[inline(always)]
    pub fn clk_unchgd(self) -> &'a mut crate::W<REG> {
        self.variant(Hsm::ClkUnchgd)
    }
}
#[doc = "Configure IP clock enable\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vce {
    #[doc = "1: Clear IP clock enable"]
    ClkClr = 1,
    #[doc = "0: IP clock enable is unchanged"]
    ClkUnchgd = 0,
}
impl From<Vce> for bool {
    #[inline(always)]
    fn from(variant: Vce) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `VCE` writer - Configure IP clock enable"]
pub type VceW<'a, REG> = crate::BitWriter<'a, REG, Vce>;
impl<'a, REG> VceW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Clear IP clock enable"]
    #[inline(always)]
    pub fn clk_clr(self) -> &'a mut crate::W<REG> {
        self.variant(Vce::ClkClr)
    }
    #[doc = "IP clock enable is unchanged"]
    #[inline(always)]
    pub fn clk_unchgd(self) -> &'a mut crate::W<REG> {
        self.variant(Vce::ClkUnchgd)
    }
}
#[doc = "Configure IP clock enable\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mcan0 {
    #[doc = "1: Clear IP clock enable"]
    ClkClr = 1,
    #[doc = "0: IP clock enable is unchanged"]
    ClkUnchgd = 0,
}
impl From<Mcan0> for bool {
    #[inline(always)]
    fn from(variant: Mcan0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MCAN0` writer - Configure IP clock enable"]
pub type Mcan0W<'a, REG> = crate::BitWriter<'a, REG, Mcan0>;
impl<'a, REG> Mcan0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Clear IP clock enable"]
    #[inline(always)]
    pub fn clk_clr(self) -> &'a mut crate::W<REG> {
        self.variant(Mcan0::ClkClr)
    }
    #[doc = "IP clock enable is unchanged"]
    #[inline(always)]
    pub fn clk_unchgd(self) -> &'a mut crate::W<REG> {
        self.variant(Mcan0::ClkUnchgd)
    }
}
#[doc = "Configure IP clock enable\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mcan1 {
    #[doc = "1: Clear IP clock enable"]
    ClkClr = 1,
    #[doc = "0: IP clock enable is unchanged"]
    ClkUnchgd = 0,
}
impl From<Mcan1> for bool {
    #[inline(always)]
    fn from(variant: Mcan1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MCAN1` writer - Configure IP clock enable"]
pub type Mcan1W<'a, REG> = crate::BitWriter<'a, REG, Mcan1>;
impl<'a, REG> Mcan1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Clear IP clock enable"]
    #[inline(always)]
    pub fn clk_clr(self) -> &'a mut crate::W<REG> {
        self.variant(Mcan1::ClkClr)
    }
    #[doc = "IP clock enable is unchanged"]
    #[inline(always)]
    pub fn clk_unchgd(self) -> &'a mut crate::W<REG> {
        self.variant(Mcan1::ClkUnchgd)
    }
}
impl W {
    #[doc = "Bit 4 - Configure IP clock enable"]
    #[inline(always)]
    pub fn hsm(&mut self) -> HsmW<'_, Clkenclr1Spec> {
        HsmW::new(self, 4)
    }
    #[doc = "Bit 5 - Configure IP clock enable"]
    #[inline(always)]
    pub fn vce(&mut self) -> VceW<'_, Clkenclr1Spec> {
        VceW::new(self, 5)
    }
    #[doc = "Bit 6 - Configure IP clock enable"]
    #[inline(always)]
    pub fn mcan0(&mut self) -> Mcan0W<'_, Clkenclr1Spec> {
        Mcan0W::new(self, 6)
    }
    #[doc = "Bit 7 - Configure IP clock enable"]
    #[inline(always)]
    pub fn mcan1(&mut self) -> Mcan1W<'_, Clkenclr1Spec> {
        Mcan1W::new(self, 7)
    }
}
#[doc = "Clock Enable Clear Register 1. This register disables IP clocks in the system. Used to clear the corresponding fields in CLKCFG1 to 0.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`clkenclr1::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Clkenclr1Spec;
impl crate::RegisterSpec for Clkenclr1Spec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`clkenclr1::W`](W) writer structure"]
impl crate::Writable for Clkenclr1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CLKENCLR1 to value 0"]
impl crate::Resettable for Clkenclr1Spec {}
