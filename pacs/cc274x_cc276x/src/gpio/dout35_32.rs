#[doc = "Register `DOUT35_32` reader"]
pub type R = crate::R<Dout35_32Spec>;
#[doc = "Register `DOUT35_32` writer"]
pub type W = crate::W<Dout35_32Spec>;
#[doc = "Data output for DIO32\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio32 {
    #[doc = "1: Output is set to 1"]
    One = 1,
    #[doc = "0: Output is set to 0"]
    Zero = 0,
}
impl From<Dio32> for bool {
    #[inline(always)]
    fn from(variant: Dio32) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO32` reader - Data output for DIO32"]
pub type Dio32R = crate::BitReader<Dio32>;
impl Dio32R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dio32 {
        match self.bits {
            true => Dio32::One,
            false => Dio32::Zero,
        }
    }
    #[doc = "Output is set to 1"]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Dio32::One
    }
    #[doc = "Output is set to 0"]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Dio32::Zero
    }
}
#[doc = "Field `DIO32` writer - Data output for DIO32"]
pub type Dio32W<'a, REG> = crate::BitWriter<'a, REG, Dio32>;
impl<'a, REG> Dio32W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Output is set to 1"]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Dio32::One)
    }
    #[doc = "Output is set to 0"]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Dio32::Zero)
    }
}
#[doc = "Data output for DIO33\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio33 {
    #[doc = "1: Output is set to 1"]
    One = 1,
    #[doc = "0: Output is set to 0"]
    Zero = 0,
}
impl From<Dio33> for bool {
    #[inline(always)]
    fn from(variant: Dio33) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO33` reader - Data output for DIO33"]
pub type Dio33R = crate::BitReader<Dio33>;
impl Dio33R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dio33 {
        match self.bits {
            true => Dio33::One,
            false => Dio33::Zero,
        }
    }
    #[doc = "Output is set to 1"]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Dio33::One
    }
    #[doc = "Output is set to 0"]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Dio33::Zero
    }
}
#[doc = "Field `DIO33` writer - Data output for DIO33"]
pub type Dio33W<'a, REG> = crate::BitWriter<'a, REG, Dio33>;
impl<'a, REG> Dio33W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Output is set to 1"]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Dio33::One)
    }
    #[doc = "Output is set to 0"]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Dio33::Zero)
    }
}
#[doc = "Data output for DIO34\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio34 {
    #[doc = "1: Output is set to 1"]
    One = 1,
    #[doc = "0: Output is set to 0"]
    Zero = 0,
}
impl From<Dio34> for bool {
    #[inline(always)]
    fn from(variant: Dio34) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO34` reader - Data output for DIO34"]
pub type Dio34R = crate::BitReader<Dio34>;
impl Dio34R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dio34 {
        match self.bits {
            true => Dio34::One,
            false => Dio34::Zero,
        }
    }
    #[doc = "Output is set to 1"]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Dio34::One
    }
    #[doc = "Output is set to 0"]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Dio34::Zero
    }
}
#[doc = "Field `DIO34` writer - Data output for DIO34"]
pub type Dio34W<'a, REG> = crate::BitWriter<'a, REG, Dio34>;
impl<'a, REG> Dio34W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Output is set to 1"]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Dio34::One)
    }
    #[doc = "Output is set to 0"]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Dio34::Zero)
    }
}
#[doc = "Data output for DIO35\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio35 {
    #[doc = "1: Output is set to 1"]
    One = 1,
    #[doc = "0: Output is set to 0"]
    Zero = 0,
}
impl From<Dio35> for bool {
    #[inline(always)]
    fn from(variant: Dio35) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO35` reader - Data output for DIO35"]
pub type Dio35R = crate::BitReader<Dio35>;
impl Dio35R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dio35 {
        match self.bits {
            true => Dio35::One,
            false => Dio35::Zero,
        }
    }
    #[doc = "Output is set to 1"]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Dio35::One
    }
    #[doc = "Output is set to 0"]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Dio35::Zero
    }
}
#[doc = "Field `DIO35` writer - Data output for DIO35"]
pub type Dio35W<'a, REG> = crate::BitWriter<'a, REG, Dio35>;
impl<'a, REG> Dio35W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Output is set to 1"]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Dio35::One)
    }
    #[doc = "Output is set to 0"]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Dio35::Zero)
    }
}
impl R {
    #[doc = "Bit 0 - Data output for DIO32"]
    #[inline(always)]
    pub fn dio32(&self) -> Dio32R {
        Dio32R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 8 - Data output for DIO33"]
    #[inline(always)]
    pub fn dio33(&self) -> Dio33R {
        Dio33R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 16 - Data output for DIO34"]
    #[inline(always)]
    pub fn dio34(&self) -> Dio34R {
        Dio34R::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 24 - Data output for DIO35"]
    #[inline(always)]
    pub fn dio35(&self) -> Dio35R {
        Dio35R::new(((self.bits >> 24) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Data output for DIO32"]
    #[inline(always)]
    pub fn dio32(&mut self) -> Dio32W<'_, Dout35_32Spec> {
        Dio32W::new(self, 0)
    }
    #[doc = "Bit 8 - Data output for DIO33"]
    #[inline(always)]
    pub fn dio33(&mut self) -> Dio33W<'_, Dout35_32Spec> {
        Dio33W::new(self, 8)
    }
    #[doc = "Bit 16 - Data output for DIO34"]
    #[inline(always)]
    pub fn dio34(&mut self) -> Dio34W<'_, Dout35_32Spec> {
        Dio34W::new(self, 16)
    }
    #[doc = "Bit 24 - Data output for DIO35"]
    #[inline(always)]
    pub fn dio35(&mut self) -> Dio35W<'_, Dout35_32Spec> {
        Dio35W::new(self, 24)
    }
}
#[doc = "Alias register for byte access to DOUT63_32\\[35:32\\] bits\n\nYou can [`read`](crate::Reg::read) this register and get [`dout35_32::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dout35_32::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dout35_32Spec;
impl crate::RegisterSpec for Dout35_32Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dout35_32::R`](R) reader structure"]
impl crate::Readable for Dout35_32Spec {}
#[doc = "`write(|w| ..)` method takes [`dout35_32::W`](W) writer structure"]
impl crate::Writable for Dout35_32Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DOUT35_32 to value 0"]
impl crate::Resettable for Dout35_32Spec {}
