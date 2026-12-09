#[doc = "Register `DOUTTGL39_36` writer"]
pub type W = crate::W<Douttgl39_36Spec>;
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
    #[doc = "Bit 0 - Toggles bit DOUT63_32.DIO36"]
    #[inline(always)]
    pub fn dio36(&mut self) -> Dio36W<'_, Douttgl39_36Spec> {
        Dio36W::new(self, 0)
    }
    #[doc = "Bit 8 - Toggles bit DOUT63_32.DIO37"]
    #[inline(always)]
    pub fn dio37(&mut self) -> Dio37W<'_, Douttgl39_36Spec> {
        Dio37W::new(self, 8)
    }
    #[doc = "Bit 16 - Toggles bit DOUT63_32.DIO38"]
    #[inline(always)]
    pub fn dio38(&mut self) -> Dio38W<'_, Douttgl39_36Spec> {
        Dio38W::new(self, 16)
    }
    #[doc = "Bit 24 - Toggles bit DOUT63_32.DIO39"]
    #[inline(always)]
    pub fn dio39(&mut self) -> Dio39W<'_, Douttgl39_36Spec> {
        Dio39W::new(self, 24)
    }
}
#[doc = "Alias regiser to toggle the corresponding bits of DOUT63_32\\[39:36\\] register.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`douttgl39_36::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Douttgl39_36Spec;
impl crate::RegisterSpec for Douttgl39_36Spec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`douttgl39_36::W`](W) writer structure"]
impl crate::Writable for Douttgl39_36Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DOUTTGL39_36 to value 0"]
impl crate::Resettable for Douttgl39_36Spec {}
