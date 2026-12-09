#[doc = "Register `DOUTTGL63_32` writer"]
pub type W = crate::W<Douttgl63_32Spec>;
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
#[doc = "Toggles bit DOUT63_32.DIO36\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio36 {
    #[doc = "1: Toggle"]
    Toggle = 1,
    #[doc = "0: No effect"]
    Noeff = 0,
}
impl From<Dio36> for bool {
    #[inline(always)]
    fn from(variant: Dio36) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO36` writer - Toggles bit DOUT63_32.DIO36"]
pub type Dio36W<'a, REG> = crate::BitWriter<'a, REG, Dio36>;
impl<'a, REG> Dio36W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Toggle"]
    #[inline(always)]
    pub fn toggle(self) -> &'a mut crate::W<REG> {
        self.variant(Dio36::Toggle)
    }
    #[doc = "No effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Dio36::Noeff)
    }
}
#[doc = "Toggles bit DOUT63_32.DIO37\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio37 {
    #[doc = "1: Toggle"]
    Toggle = 1,
    #[doc = "0: No effect"]
    Noeff = 0,
}
impl From<Dio37> for bool {
    #[inline(always)]
    fn from(variant: Dio37) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO37` writer - Toggles bit DOUT63_32.DIO37"]
pub type Dio37W<'a, REG> = crate::BitWriter<'a, REG, Dio37>;
impl<'a, REG> Dio37W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Toggle"]
    #[inline(always)]
    pub fn toggle(self) -> &'a mut crate::W<REG> {
        self.variant(Dio37::Toggle)
    }
    #[doc = "No effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Dio37::Noeff)
    }
}
#[doc = "Toggles bit DOUT63_32.DIO38\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio38 {
    #[doc = "1: Toggle"]
    Toggle = 1,
    #[doc = "0: No effect"]
    Noeff = 0,
}
impl From<Dio38> for bool {
    #[inline(always)]
    fn from(variant: Dio38) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO38` writer - Toggles bit DOUT63_32.DIO38"]
pub type Dio38W<'a, REG> = crate::BitWriter<'a, REG, Dio38>;
impl<'a, REG> Dio38W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Toggle"]
    #[inline(always)]
    pub fn toggle(self) -> &'a mut crate::W<REG> {
        self.variant(Dio38::Toggle)
    }
    #[doc = "No effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Dio38::Noeff)
    }
}
#[doc = "Toggles bit DOUT63_32.DIO39\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio39 {
    #[doc = "1: Toggle"]
    Toggle = 1,
    #[doc = "0: No effect"]
    Noeff = 0,
}
impl From<Dio39> for bool {
    #[inline(always)]
    fn from(variant: Dio39) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO39` writer - Toggles bit DOUT63_32.DIO39"]
pub type Dio39W<'a, REG> = crate::BitWriter<'a, REG, Dio39>;
impl<'a, REG> Dio39W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Toggle"]
    #[inline(always)]
    pub fn toggle(self) -> &'a mut crate::W<REG> {
        self.variant(Dio39::Toggle)
    }
    #[doc = "No effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Dio39::Noeff)
    }
}
impl W {
    #[doc = "Bit 0 - Toggles bit DOUT63_32.DIO32"]
    #[inline(always)]
    pub fn dio32(&mut self) -> Dio32W<'_, Douttgl63_32Spec> {
        Dio32W::new(self, 0)
    }
    #[doc = "Bit 1 - Toggles bit DOUT63_32.DIO33"]
    #[inline(always)]
    pub fn dio33(&mut self) -> Dio33W<'_, Douttgl63_32Spec> {
        Dio33W::new(self, 1)
    }
    #[doc = "Bit 2 - Toggles bit DOUT63_32.DIO34"]
    #[inline(always)]
    pub fn dio34(&mut self) -> Dio34W<'_, Douttgl63_32Spec> {
        Dio34W::new(self, 2)
    }
    #[doc = "Bit 3 - Toggles bit DOUT63_32.DIO35"]
    #[inline(always)]
    pub fn dio35(&mut self) -> Dio35W<'_, Douttgl63_32Spec> {
        Dio35W::new(self, 3)
    }
    #[doc = "Bit 4 - Toggles bit DOUT63_32.DIO36"]
    #[inline(always)]
    pub fn dio36(&mut self) -> Dio36W<'_, Douttgl63_32Spec> {
        Dio36W::new(self, 4)
    }
    #[doc = "Bit 5 - Toggles bit DOUT63_32.DIO37"]
    #[inline(always)]
    pub fn dio37(&mut self) -> Dio37W<'_, Douttgl63_32Spec> {
        Dio37W::new(self, 5)
    }
    #[doc = "Bit 6 - Toggles bit DOUT63_32.DIO38"]
    #[inline(always)]
    pub fn dio38(&mut self) -> Dio38W<'_, Douttgl63_32Spec> {
        Dio38W::new(self, 6)
    }
    #[doc = "Bit 7 - Toggles bit DOUT63_32.DIO39"]
    #[inline(always)]
    pub fn dio39(&mut self) -> Dio39W<'_, Douttgl63_32Spec> {
        Dio39W::new(self, 7)
    }
}
#[doc = "Alias regiser to toggle the corresponding bits of DOUT63_32 register.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`douttgl63_32::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Douttgl63_32Spec;
impl crate::RegisterSpec for Douttgl63_32Spec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`douttgl63_32::W`](W) writer structure"]
impl crate::Writable for Douttgl63_32Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DOUTTGL63_32 to value 0"]
impl crate::Resettable for Douttgl63_32Spec {}
