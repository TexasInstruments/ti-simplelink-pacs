#[doc = "Register `IMCLREX` writer"]
pub type W = crate::W<ImclrexSpec>;
#[doc = "Clears DIO32 in IMASK\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio32 {
    #[doc = "1: Clear interrupt mask"]
    Clr = 1,
    #[doc = "0: Writing 0 has no effect"]
    Noeff = 0,
}
impl From<Dio32> for bool {
    #[inline(always)]
    fn from(variant: Dio32) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO32` writer - Clears DIO32 in IMASK"]
pub type Dio32W<'a, REG> = crate::BitWriter<'a, REG, Dio32>;
impl<'a, REG> Dio32W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Clear interrupt mask"]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Dio32::Clr)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Dio32::Noeff)
    }
}
#[doc = "Clears DIO33 in IMASK\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio33 {
    #[doc = "1: Clear interrupt mask"]
    Clr = 1,
    #[doc = "0: Writing 0 has no effect"]
    Noeff = 0,
}
impl From<Dio33> for bool {
    #[inline(always)]
    fn from(variant: Dio33) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO33` writer - Clears DIO33 in IMASK"]
pub type Dio33W<'a, REG> = crate::BitWriter<'a, REG, Dio33>;
impl<'a, REG> Dio33W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Clear interrupt mask"]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Dio33::Clr)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Dio33::Noeff)
    }
}
#[doc = "Clears DIO34 in IMASK\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio34 {
    #[doc = "1: Clear interrupt mask"]
    Clr = 1,
    #[doc = "0: Writing 0 has no effect"]
    Noeff = 0,
}
impl From<Dio34> for bool {
    #[inline(always)]
    fn from(variant: Dio34) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO34` writer - Clears DIO34 in IMASK"]
pub type Dio34W<'a, REG> = crate::BitWriter<'a, REG, Dio34>;
impl<'a, REG> Dio34W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Clear interrupt mask"]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Dio34::Clr)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Dio34::Noeff)
    }
}
#[doc = "Clears DIO35 in IMASK\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio35 {
    #[doc = "1: Clear interrupt mask"]
    Clr = 1,
    #[doc = "0: Writing 0 has no effect"]
    Noeff = 0,
}
impl From<Dio35> for bool {
    #[inline(always)]
    fn from(variant: Dio35) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO35` writer - Clears DIO35 in IMASK"]
pub type Dio35W<'a, REG> = crate::BitWriter<'a, REG, Dio35>;
impl<'a, REG> Dio35W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Clear interrupt mask"]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Dio35::Clr)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Dio35::Noeff)
    }
}
#[doc = "Clears DIO36 in IMASK\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio36 {
    #[doc = "1: Clear interrupt mask"]
    Clr = 1,
    #[doc = "0: Writing 0 has no effect"]
    Noeff = 0,
}
impl From<Dio36> for bool {
    #[inline(always)]
    fn from(variant: Dio36) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO36` writer - Clears DIO36 in IMASK"]
pub type Dio36W<'a, REG> = crate::BitWriter<'a, REG, Dio36>;
impl<'a, REG> Dio36W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Clear interrupt mask"]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Dio36::Clr)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Dio36::Noeff)
    }
}
#[doc = "Clears DIO37 in IMASK\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio37 {
    #[doc = "1: Clear interrupt mask"]
    Clr = 1,
    #[doc = "0: Writing 0 has no effect"]
    Noeff = 0,
}
impl From<Dio37> for bool {
    #[inline(always)]
    fn from(variant: Dio37) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO37` writer - Clears DIO37 in IMASK"]
pub type Dio37W<'a, REG> = crate::BitWriter<'a, REG, Dio37>;
impl<'a, REG> Dio37W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Clear interrupt mask"]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Dio37::Clr)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Dio37::Noeff)
    }
}
#[doc = "Clears DIO38 in IMASK\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio38 {
    #[doc = "1: Clear interrupt mask"]
    Clr = 1,
    #[doc = "0: Writing 0 has no effect"]
    Noeff = 0,
}
impl From<Dio38> for bool {
    #[inline(always)]
    fn from(variant: Dio38) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO38` writer - Clears DIO38 in IMASK"]
pub type Dio38W<'a, REG> = crate::BitWriter<'a, REG, Dio38>;
impl<'a, REG> Dio38W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Clear interrupt mask"]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Dio38::Clr)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Dio38::Noeff)
    }
}
#[doc = "Clears DIO39 in IMASK\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio39 {
    #[doc = "1: Clear interrupt mask"]
    Clr = 1,
    #[doc = "0: Writing 0 has no effect"]
    Noeff = 0,
}
impl From<Dio39> for bool {
    #[inline(always)]
    fn from(variant: Dio39) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO39` writer - Clears DIO39 in IMASK"]
pub type Dio39W<'a, REG> = crate::BitWriter<'a, REG, Dio39>;
impl<'a, REG> Dio39W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Clear interrupt mask"]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Dio39::Clr)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Dio39::Noeff)
    }
}
impl W {
    #[doc = "Bit 0 - Clears DIO32 in IMASK"]
    #[inline(always)]
    pub fn dio32(&mut self) -> Dio32W<'_, ImclrexSpec> {
        Dio32W::new(self, 0)
    }
    #[doc = "Bit 1 - Clears DIO33 in IMASK"]
    #[inline(always)]
    pub fn dio33(&mut self) -> Dio33W<'_, ImclrexSpec> {
        Dio33W::new(self, 1)
    }
    #[doc = "Bit 2 - Clears DIO34 in IMASK"]
    #[inline(always)]
    pub fn dio34(&mut self) -> Dio34W<'_, ImclrexSpec> {
        Dio34W::new(self, 2)
    }
    #[doc = "Bit 3 - Clears DIO35 in IMASK"]
    #[inline(always)]
    pub fn dio35(&mut self) -> Dio35W<'_, ImclrexSpec> {
        Dio35W::new(self, 3)
    }
    #[doc = "Bit 4 - Clears DIO36 in IMASK"]
    #[inline(always)]
    pub fn dio36(&mut self) -> Dio36W<'_, ImclrexSpec> {
        Dio36W::new(self, 4)
    }
    #[doc = "Bit 5 - Clears DIO37 in IMASK"]
    #[inline(always)]
    pub fn dio37(&mut self) -> Dio37W<'_, ImclrexSpec> {
        Dio37W::new(self, 5)
    }
    #[doc = "Bit 6 - Clears DIO38 in IMASK"]
    #[inline(always)]
    pub fn dio38(&mut self) -> Dio38W<'_, ImclrexSpec> {
        Dio38W::new(self, 6)
    }
    #[doc = "Bit 7 - Clears DIO39 in IMASK"]
    #[inline(always)]
    pub fn dio39(&mut self) -> Dio39W<'_, ImclrexSpec> {
        Dio39W::new(self, 7)
    }
}
#[doc = "Clear interrupt mask in IMASK by writing a one\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`imclrex::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ImclrexSpec;
impl crate::RegisterSpec for ImclrexSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`imclrex::W`](W) writer structure"]
impl crate::Writable for ImclrexSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets IMCLREX to value 0"]
impl crate::Resettable for ImclrexSpec {}
