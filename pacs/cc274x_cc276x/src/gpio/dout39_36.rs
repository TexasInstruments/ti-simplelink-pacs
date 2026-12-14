#[doc = "Register `DOUT39_36` reader"]
pub type R = crate::R<Dout39_36Spec>;
#[doc = "Register `DOUT39_36` writer"]
pub type W = crate::W<Dout39_36Spec>;
#[doc = "Data output for DIO36\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio36 {
    #[doc = "1: Output is set to 1"]
    One = 1,
    #[doc = "0: Output is set to 0"]
    Zero = 0,
}
impl From<Dio36> for bool {
    #[inline(always)]
    fn from(variant: Dio36) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO36` reader - Data output for DIO36"]
pub type Dio36R = crate::BitReader<Dio36>;
impl Dio36R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dio36 {
        match self.bits {
            true => Dio36::One,
            false => Dio36::Zero,
        }
    }
    #[doc = "Output is set to 1"]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Dio36::One
    }
    #[doc = "Output is set to 0"]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Dio36::Zero
    }
}
#[doc = "Field `DIO36` writer - Data output for DIO36"]
pub type Dio36W<'a, REG> = crate::BitWriter<'a, REG, Dio36>;
impl<'a, REG> Dio36W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Output is set to 1"]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Dio36::One)
    }
    #[doc = "Output is set to 0"]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Dio36::Zero)
    }
}
#[doc = "Data output for DIO37\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio37 {
    #[doc = "1: Output is set to 1"]
    One = 1,
    #[doc = "0: Output is set to 0"]
    Zero = 0,
}
impl From<Dio37> for bool {
    #[inline(always)]
    fn from(variant: Dio37) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO37` reader - Data output for DIO37"]
pub type Dio37R = crate::BitReader<Dio37>;
impl Dio37R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dio37 {
        match self.bits {
            true => Dio37::One,
            false => Dio37::Zero,
        }
    }
    #[doc = "Output is set to 1"]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Dio37::One
    }
    #[doc = "Output is set to 0"]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Dio37::Zero
    }
}
#[doc = "Field `DIO37` writer - Data output for DIO37"]
pub type Dio37W<'a, REG> = crate::BitWriter<'a, REG, Dio37>;
impl<'a, REG> Dio37W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Output is set to 1"]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Dio37::One)
    }
    #[doc = "Output is set to 0"]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Dio37::Zero)
    }
}
#[doc = "Data output for DIO38\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio38 {
    #[doc = "1: Output is set to 1"]
    One = 1,
    #[doc = "0: Output is set to 0"]
    Zero = 0,
}
impl From<Dio38> for bool {
    #[inline(always)]
    fn from(variant: Dio38) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO38` reader - Data output for DIO38"]
pub type Dio38R = crate::BitReader<Dio38>;
impl Dio38R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dio38 {
        match self.bits {
            true => Dio38::One,
            false => Dio38::Zero,
        }
    }
    #[doc = "Output is set to 1"]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Dio38::One
    }
    #[doc = "Output is set to 0"]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Dio38::Zero
    }
}
#[doc = "Field `DIO38` writer - Data output for DIO38"]
pub type Dio38W<'a, REG> = crate::BitWriter<'a, REG, Dio38>;
impl<'a, REG> Dio38W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Output is set to 1"]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Dio38::One)
    }
    #[doc = "Output is set to 0"]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Dio38::Zero)
    }
}
#[doc = "Data output for DIO39\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio39 {
    #[doc = "1: Output is set to 1"]
    One = 1,
    #[doc = "0: Output is set to 0"]
    Zero = 0,
}
impl From<Dio39> for bool {
    #[inline(always)]
    fn from(variant: Dio39) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO39` reader - Data output for DIO39"]
pub type Dio39R = crate::BitReader<Dio39>;
impl Dio39R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dio39 {
        match self.bits {
            true => Dio39::One,
            false => Dio39::Zero,
        }
    }
    #[doc = "Output is set to 1"]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Dio39::One
    }
    #[doc = "Output is set to 0"]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Dio39::Zero
    }
}
#[doc = "Field `DIO39` writer - Data output for DIO39"]
pub type Dio39W<'a, REG> = crate::BitWriter<'a, REG, Dio39>;
impl<'a, REG> Dio39W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Output is set to 1"]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Dio39::One)
    }
    #[doc = "Output is set to 0"]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Dio39::Zero)
    }
}
impl R {
    #[doc = "Bit 0 - Data output for DIO36"]
    #[inline(always)]
    pub fn dio36(&self) -> Dio36R {
        Dio36R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 8 - Data output for DIO37"]
    #[inline(always)]
    pub fn dio37(&self) -> Dio37R {
        Dio37R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 16 - Data output for DIO38"]
    #[inline(always)]
    pub fn dio38(&self) -> Dio38R {
        Dio38R::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 24 - Data output for DIO39"]
    #[inline(always)]
    pub fn dio39(&self) -> Dio39R {
        Dio39R::new(((self.bits >> 24) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Data output for DIO36"]
    #[inline(always)]
    pub fn dio36(&mut self) -> Dio36W<'_, Dout39_36Spec> {
        Dio36W::new(self, 0)
    }
    #[doc = "Bit 8 - Data output for DIO37"]
    #[inline(always)]
    pub fn dio37(&mut self) -> Dio37W<'_, Dout39_36Spec> {
        Dio37W::new(self, 8)
    }
    #[doc = "Bit 16 - Data output for DIO38"]
    #[inline(always)]
    pub fn dio38(&mut self) -> Dio38W<'_, Dout39_36Spec> {
        Dio38W::new(self, 16)
    }
    #[doc = "Bit 24 - Data output for DIO39"]
    #[inline(always)]
    pub fn dio39(&mut self) -> Dio39W<'_, Dout39_36Spec> {
        Dio39W::new(self, 24)
    }
}
#[doc = "Alias register for byte access to DOUT63_32\\[39:36\\] bits\n\nYou can [`read`](crate::Reg::read) this register and get [`dout39_36::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dout39_36::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dout39_36Spec;
impl crate::RegisterSpec for Dout39_36Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dout39_36::R`](R) reader structure"]
impl crate::Readable for Dout39_36Spec {}
#[doc = "`write(|w| ..)` method takes [`dout39_36::W`](W) writer structure"]
impl crate::Writable for Dout39_36Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DOUT39_36 to value 0"]
impl crate::Resettable for Dout39_36Spec {}
