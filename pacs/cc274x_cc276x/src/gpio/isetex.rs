#[doc = "Register `ISETEX` writer"]
pub type W = crate::W<IsetexSpec>;
#[doc = "Set DIO32 in RIS\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio32 {
    #[doc = "1: Set Interrupt"]
    Set = 1,
    #[doc = "0: Writing 0 has no effect"]
    Noeff = 0,
}
impl From<Dio32> for bool {
    #[inline(always)]
    fn from(variant: Dio32) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO32` writer - Set DIO32 in RIS"]
pub type Dio32W<'a, REG> = crate::BitWriter<'a, REG, Dio32>;
impl<'a, REG> Dio32W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set Interrupt"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Dio32::Set)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Dio32::Noeff)
    }
}
#[doc = "Set DIO33 in RIS\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio33 {
    #[doc = "1: Set Interrupt"]
    Set = 1,
    #[doc = "0: Writing 0 has no effect"]
    Noeff = 0,
}
impl From<Dio33> for bool {
    #[inline(always)]
    fn from(variant: Dio33) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO33` writer - Set DIO33 in RIS"]
pub type Dio33W<'a, REG> = crate::BitWriter<'a, REG, Dio33>;
impl<'a, REG> Dio33W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set Interrupt"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Dio33::Set)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Dio33::Noeff)
    }
}
#[doc = "Set DIO34 in RIS\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio34 {
    #[doc = "1: Set Interrupt"]
    Set = 1,
    #[doc = "0: Writing 0 has no effect"]
    Noeff = 0,
}
impl From<Dio34> for bool {
    #[inline(always)]
    fn from(variant: Dio34) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO34` writer - Set DIO34 in RIS"]
pub type Dio34W<'a, REG> = crate::BitWriter<'a, REG, Dio34>;
impl<'a, REG> Dio34W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set Interrupt"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Dio34::Set)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Dio34::Noeff)
    }
}
#[doc = "Set DIO35 in RIS\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio35 {
    #[doc = "1: Set Interrupt"]
    Set = 1,
    #[doc = "0: Writing 0 has no effect"]
    Noeff = 0,
}
impl From<Dio35> for bool {
    #[inline(always)]
    fn from(variant: Dio35) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO35` writer - Set DIO35 in RIS"]
pub type Dio35W<'a, REG> = crate::BitWriter<'a, REG, Dio35>;
impl<'a, REG> Dio35W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set Interrupt"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Dio35::Set)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Dio35::Noeff)
    }
}
#[doc = "Set DIO36 in RIS\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio36 {
    #[doc = "1: Set Interrupt"]
    Set = 1,
    #[doc = "0: Writing 0 has no effect"]
    Noeff = 0,
}
impl From<Dio36> for bool {
    #[inline(always)]
    fn from(variant: Dio36) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO36` writer - Set DIO36 in RIS"]
pub type Dio36W<'a, REG> = crate::BitWriter<'a, REG, Dio36>;
impl<'a, REG> Dio36W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set Interrupt"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Dio36::Set)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Dio36::Noeff)
    }
}
#[doc = "Set DIO37 in RIS\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio37 {
    #[doc = "1: Set Interrupt"]
    Set = 1,
    #[doc = "0: Writing 0 has no effect"]
    Noeff = 0,
}
impl From<Dio37> for bool {
    #[inline(always)]
    fn from(variant: Dio37) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO37` writer - Set DIO37 in RIS"]
pub type Dio37W<'a, REG> = crate::BitWriter<'a, REG, Dio37>;
impl<'a, REG> Dio37W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set Interrupt"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Dio37::Set)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Dio37::Noeff)
    }
}
#[doc = "Set DIO38 in RIS\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio38 {
    #[doc = "1: Set Interrupt"]
    Set = 1,
    #[doc = "0: Writing 0 has no effect"]
    Noeff = 0,
}
impl From<Dio38> for bool {
    #[inline(always)]
    fn from(variant: Dio38) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO38` writer - Set DIO38 in RIS"]
pub type Dio38W<'a, REG> = crate::BitWriter<'a, REG, Dio38>;
impl<'a, REG> Dio38W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set Interrupt"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Dio38::Set)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Dio38::Noeff)
    }
}
#[doc = "Set DIO39 in RIS\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio39 {
    #[doc = "1: Set Interrupt"]
    Set = 1,
    #[doc = "0: Writing 0 has no effect"]
    Noeff = 0,
}
impl From<Dio39> for bool {
    #[inline(always)]
    fn from(variant: Dio39) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO39` writer - Set DIO39 in RIS"]
pub type Dio39W<'a, REG> = crate::BitWriter<'a, REG, Dio39>;
impl<'a, REG> Dio39W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set Interrupt"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Dio39::Set)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Dio39::Noeff)
    }
}
impl W {
    #[doc = "Bit 0 - Set DIO32 in RIS"]
    #[inline(always)]
    pub fn dio32(&mut self) -> Dio32W<'_, IsetexSpec> {
        Dio32W::new(self, 0)
    }
    #[doc = "Bit 1 - Set DIO33 in RIS"]
    #[inline(always)]
    pub fn dio33(&mut self) -> Dio33W<'_, IsetexSpec> {
        Dio33W::new(self, 1)
    }
    #[doc = "Bit 2 - Set DIO34 in RIS"]
    #[inline(always)]
    pub fn dio34(&mut self) -> Dio34W<'_, IsetexSpec> {
        Dio34W::new(self, 2)
    }
    #[doc = "Bit 3 - Set DIO35 in RIS"]
    #[inline(always)]
    pub fn dio35(&mut self) -> Dio35W<'_, IsetexSpec> {
        Dio35W::new(self, 3)
    }
    #[doc = "Bit 4 - Set DIO36 in RIS"]
    #[inline(always)]
    pub fn dio36(&mut self) -> Dio36W<'_, IsetexSpec> {
        Dio36W::new(self, 4)
    }
    #[doc = "Bit 5 - Set DIO37 in RIS"]
    #[inline(always)]
    pub fn dio37(&mut self) -> Dio37W<'_, IsetexSpec> {
        Dio37W::new(self, 5)
    }
    #[doc = "Bit 6 - Set DIO38 in RIS"]
    #[inline(always)]
    pub fn dio38(&mut self) -> Dio38W<'_, IsetexSpec> {
        Dio38W::new(self, 6)
    }
    #[doc = "Bit 7 - Set DIO39 in RIS"]
    #[inline(always)]
    pub fn dio39(&mut self) -> Dio39W<'_, IsetexSpec> {
        Dio39W::new(self, 7)
    }
}
#[doc = "Set interrupt flag in RIS by writing a one\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`isetex::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IsetexSpec;
impl crate::RegisterSpec for IsetexSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`isetex::W`](W) writer structure"]
impl crate::Writable for IsetexSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ISETEX to value 0"]
impl crate::Resettable for IsetexSpec {}
