#[doc = "Register `DOUTTGL35_32` writer"]
pub type W = crate::W<Douttgl35_32Spec>;
#[doc = "Toggles bit DOUT63_32.DIO32\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio32 {
    #[doc = "1: Toggle"]
    Toggle = 1,
    #[doc = "0: No effect"]
    Noeff = 0,
}
impl From<Dio32> for bool {
    #[inline(always)]
    fn from(variant: Dio32) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO32` writer - Toggles bit DOUT63_32.DIO32"]
pub type Dio32W<'a, REG> = crate::BitWriter<'a, REG, Dio32>;
impl<'a, REG> Dio32W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Toggle"]
    #[inline(always)]
    pub fn toggle(self) -> &'a mut crate::W<REG> {
        self.variant(Dio32::Toggle)
    }
    #[doc = "No effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Dio32::Noeff)
    }
}
#[doc = "Toggles bit DOUT63_32.DIO33\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio33 {
    #[doc = "1: Toggle"]
    Toggle = 1,
    #[doc = "0: No effect"]
    Noeff = 0,
}
impl From<Dio33> for bool {
    #[inline(always)]
    fn from(variant: Dio33) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO33` writer - Toggles bit DOUT63_32.DIO33"]
pub type Dio33W<'a, REG> = crate::BitWriter<'a, REG, Dio33>;
impl<'a, REG> Dio33W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Toggle"]
    #[inline(always)]
    pub fn toggle(self) -> &'a mut crate::W<REG> {
        self.variant(Dio33::Toggle)
    }
    #[doc = "No effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Dio33::Noeff)
    }
}
#[doc = "Toggles bit DOUT63_32.DIO34\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio34 {
    #[doc = "1: Toggle"]
    Toggle = 1,
    #[doc = "0: No effect"]
    Noeff = 0,
}
impl From<Dio34> for bool {
    #[inline(always)]
    fn from(variant: Dio34) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO34` writer - Toggles bit DOUT63_32.DIO34"]
pub type Dio34W<'a, REG> = crate::BitWriter<'a, REG, Dio34>;
impl<'a, REG> Dio34W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Toggle"]
    #[inline(always)]
    pub fn toggle(self) -> &'a mut crate::W<REG> {
        self.variant(Dio34::Toggle)
    }
    #[doc = "No effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Dio34::Noeff)
    }
}
#[doc = "Toggles bit DOUT63_32.DIO35\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio35 {
    #[doc = "1: Toggle"]
    Toggle = 1,
    #[doc = "0: No effect"]
    Noeff = 0,
}
impl From<Dio35> for bool {
    #[inline(always)]
    fn from(variant: Dio35) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO35` writer - Toggles bit DOUT63_32.DIO35"]
pub type Dio35W<'a, REG> = crate::BitWriter<'a, REG, Dio35>;
impl<'a, REG> Dio35W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Toggle"]
    #[inline(always)]
    pub fn toggle(self) -> &'a mut crate::W<REG> {
        self.variant(Dio35::Toggle)
    }
    #[doc = "No effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Dio35::Noeff)
    }
}
impl W {
    #[doc = "Bit 0 - Toggles bit DOUT63_32.DIO32"]
    #[inline(always)]
    pub fn dio32(&mut self) -> Dio32W<'_, Douttgl35_32Spec> {
        Dio32W::new(self, 0)
    }
    #[doc = "Bit 8 - Toggles bit DOUT63_32.DIO33"]
    #[inline(always)]
    pub fn dio33(&mut self) -> Dio33W<'_, Douttgl35_32Spec> {
        Dio33W::new(self, 8)
    }
    #[doc = "Bit 16 - Toggles bit DOUT63_32.DIO34"]
    #[inline(always)]
    pub fn dio34(&mut self) -> Dio34W<'_, Douttgl35_32Spec> {
        Dio34W::new(self, 16)
    }
    #[doc = "Bit 24 - Toggles bit DOUT63_32.DIO35"]
    #[inline(always)]
    pub fn dio35(&mut self) -> Dio35W<'_, Douttgl35_32Spec> {
        Dio35W::new(self, 24)
    }
}
#[doc = "Alias regiser to toggle the corresponding bits of DOUT63_32\\[35:32\\] register.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`douttgl35_32::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Douttgl35_32Spec;
impl crate::RegisterSpec for Douttgl35_32Spec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`douttgl35_32::W`](W) writer structure"]
impl crate::Writable for Douttgl35_32Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DOUTTGL35_32 to value 0"]
impl crate::Resettable for Douttgl35_32Spec {}
