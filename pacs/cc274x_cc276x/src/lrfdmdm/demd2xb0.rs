#[doc = "Register `DEMD2XB0` reader"]
pub type R = crate::R<Demd2xb0Spec>;
#[doc = "Register `DEMD2XB0` writer"]
pub type W = crate::W<Demd2xb0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum B1srcsel {
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Pdif2 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Stim = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Input = 0,
}
impl From<B1srcsel> for u8 {
    #[inline(always)]
    fn from(variant: B1srcsel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for B1srcsel {
    type Ux = u8;
}
impl crate::IsEnum for B1srcsel {}
#[doc = "Field `B1SRCSEL` reader - Internal. Only to be used through TI provided API."]
pub type B1srcselR = crate::FieldReader<B1srcsel>;
impl B1srcselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<B1srcsel> {
        match self.bits {
            2 => Some(B1srcsel::Pdif2),
            1 => Some(B1srcsel::Stim),
            0 => Some(B1srcsel::Input),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_pdif2(&self) -> bool {
        *self == B1srcsel::Pdif2
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_stim(&self) -> bool {
        *self == B1srcsel::Stim
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_input(&self) -> bool {
        *self == B1srcsel::Input
    }
}
#[doc = "Field `B1SRCSEL` writer - Internal. Only to be used through TI provided API."]
pub type B1srcselW<'a, REG> = crate::FieldWriter<'a, REG, 2, B1srcsel>;
impl<'a, REG> B1srcselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pdif2(self) -> &'a mut crate::W<REG> {
        self.variant(B1srcsel::Pdif2)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn stim(self) -> &'a mut crate::W<REG> {
        self.variant(B1srcsel::Stim)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn input(self) -> &'a mut crate::W<REG> {
        self.variant(B1srcsel::Input)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum B2srcsel {
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Pdif2 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Mafc = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Input = 0,
}
impl From<B2srcsel> for u8 {
    #[inline(always)]
    fn from(variant: B2srcsel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for B2srcsel {
    type Ux = u8;
}
impl crate::IsEnum for B2srcsel {}
#[doc = "Field `B2SRCSEL` reader - Internal. Only to be used through TI provided API."]
pub type B2srcselR = crate::FieldReader<B2srcsel>;
impl B2srcselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<B2srcsel> {
        match self.bits {
            2 => Some(B2srcsel::Pdif2),
            1 => Some(B2srcsel::Mafc),
            0 => Some(B2srcsel::Input),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_pdif2(&self) -> bool {
        *self == B2srcsel::Pdif2
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_mafc(&self) -> bool {
        *self == B2srcsel::Mafc
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_input(&self) -> bool {
        *self == B2srcsel::Input
    }
}
#[doc = "Field `B2SRCSEL` writer - Internal. Only to be used through TI provided API."]
pub type B2srcselW<'a, REG> = crate::FieldWriter<'a, REG, 2, B2srcsel>;
impl<'a, REG> B2srcselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pdif2(self) -> &'a mut crate::W<REG> {
        self.variant(B2srcsel::Pdif2)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mafc(self) -> &'a mut crate::W<REG> {
        self.variant(B2srcsel::Mafc)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn input(self) -> &'a mut crate::W<REG> {
        self.variant(B2srcsel::Input)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Outsrcsel1 {
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Pdif2 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Stim = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Mafc = 0,
}
impl From<Outsrcsel1> for u8 {
    #[inline(always)]
    fn from(variant: Outsrcsel1) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Outsrcsel1 {
    type Ux = u8;
}
impl crate::IsEnum for Outsrcsel1 {}
#[doc = "Field `OUTSRCSEL1` reader - Internal. Only to be used through TI provided API."]
pub type Outsrcsel1R = crate::FieldReader<Outsrcsel1>;
impl Outsrcsel1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Outsrcsel1> {
        match self.bits {
            2 => Some(Outsrcsel1::Pdif2),
            1 => Some(Outsrcsel1::Stim),
            0 => Some(Outsrcsel1::Mafc),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_pdif2(&self) -> bool {
        *self == Outsrcsel1::Pdif2
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_stim(&self) -> bool {
        *self == Outsrcsel1::Stim
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_mafc(&self) -> bool {
        *self == Outsrcsel1::Mafc
    }
}
#[doc = "Field `OUTSRCSEL1` writer - Internal. Only to be used through TI provided API."]
pub type Outsrcsel1W<'a, REG> = crate::FieldWriter<'a, REG, 2, Outsrcsel1>;
impl<'a, REG> Outsrcsel1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pdif2(self) -> &'a mut crate::W<REG> {
        self.variant(Outsrcsel1::Pdif2)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn stim(self) -> &'a mut crate::W<REG> {
        self.variant(Outsrcsel1::Stim)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mafc(self) -> &'a mut crate::W<REG> {
        self.variant(Outsrcsel1::Mafc)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Outsrcsel2 {
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Pdif2 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Stim = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Mafc = 0,
}
impl From<Outsrcsel2> for u8 {
    #[inline(always)]
    fn from(variant: Outsrcsel2) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Outsrcsel2 {
    type Ux = u8;
}
impl crate::IsEnum for Outsrcsel2 {}
#[doc = "Field `OUTSRCSEL2` reader - Internal. Only to be used through TI provided API."]
pub type Outsrcsel2R = crate::FieldReader<Outsrcsel2>;
impl Outsrcsel2R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Outsrcsel2> {
        match self.bits {
            2 => Some(Outsrcsel2::Pdif2),
            1 => Some(Outsrcsel2::Stim),
            0 => Some(Outsrcsel2::Mafc),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_pdif2(&self) -> bool {
        *self == Outsrcsel2::Pdif2
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_stim(&self) -> bool {
        *self == Outsrcsel2::Stim
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_mafc(&self) -> bool {
        *self == Outsrcsel2::Mafc
    }
}
#[doc = "Field `OUTSRCSEL2` writer - Internal. Only to be used through TI provided API."]
pub type Outsrcsel2W<'a, REG> = crate::FieldWriter<'a, REG, 2, Outsrcsel2>;
impl<'a, REG> Outsrcsel2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pdif2(self) -> &'a mut crate::W<REG> {
        self.variant(Outsrcsel2::Pdif2)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn stim(self) -> &'a mut crate::W<REG> {
        self.variant(Outsrcsel2::Stim)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mafc(self) -> &'a mut crate::W<REG> {
        self.variant(Outsrcsel2::Mafc)
    }
}
#[doc = "Field `OUT1PASSTHROUGH` reader - Internal. Only to be used through TI provided API."]
pub type Out1passthroughR = crate::BitReader;
#[doc = "Field `OUT1PASSTHROUGH` writer - Internal. Only to be used through TI provided API."]
pub type Out1passthroughW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `OUT2PASSTHROUGH` reader - Internal. Only to be used through TI provided API."]
pub type Out2passthroughR = crate::BitReader;
#[doc = "Field `OUT2PASSTHROUGH` writer - Internal. Only to be used through TI provided API."]
pub type Out2passthroughW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum B3srcsel {
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Stim = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Mafc = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Input = 0,
}
impl From<B3srcsel> for u8 {
    #[inline(always)]
    fn from(variant: B3srcsel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for B3srcsel {
    type Ux = u8;
}
impl crate::IsEnum for B3srcsel {}
#[doc = "Field `B3SRCSEL` reader - Internal. Only to be used through TI provided API."]
pub type B3srcselR = crate::FieldReader<B3srcsel>;
impl B3srcselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<B3srcsel> {
        match self.bits {
            2 => Some(B3srcsel::Stim),
            1 => Some(B3srcsel::Mafc),
            0 => Some(B3srcsel::Input),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_stim(&self) -> bool {
        *self == B3srcsel::Stim
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_mafc(&self) -> bool {
        *self == B3srcsel::Mafc
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_input(&self) -> bool {
        *self == B3srcsel::Input
    }
}
#[doc = "Field `B3SRCSEL` writer - Internal. Only to be used through TI provided API."]
pub type B3srcselW<'a, REG> = crate::FieldWriter<'a, REG, 2, B3srcsel>;
impl<'a, REG> B3srcselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn stim(self) -> &'a mut crate::W<REG> {
        self.variant(B3srcsel::Stim)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mafc(self) -> &'a mut crate::W<REG> {
        self.variant(B3srcsel::Mafc)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn input(self) -> &'a mut crate::W<REG> {
        self.variant(B3srcsel::Input)
    }
}
impl R {
    #[doc = "Bits 0:1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn b1srcsel(&self) -> B1srcselR {
        B1srcselR::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn b2srcsel(&self) -> B2srcselR {
        B2srcselR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn outsrcsel1(&self) -> Outsrcsel1R {
        Outsrcsel1R::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn outsrcsel2(&self) -> Outsrcsel2R {
        Outsrcsel2R::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn out1passthrough(&self) -> Out1passthroughR {
        Out1passthroughR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn out2passthrough(&self) -> Out2passthroughR {
        Out2passthroughR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bits 10:11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn b3srcsel(&self) -> B3srcselR {
        B3srcselR::new(((self.bits >> 10) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn b1srcsel(&mut self) -> B1srcselW<'_, Demd2xb0Spec> {
        B1srcselW::new(self, 0)
    }
    #[doc = "Bits 2:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn b2srcsel(&mut self) -> B2srcselW<'_, Demd2xb0Spec> {
        B2srcselW::new(self, 2)
    }
    #[doc = "Bits 4:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn outsrcsel1(&mut self) -> Outsrcsel1W<'_, Demd2xb0Spec> {
        Outsrcsel1W::new(self, 4)
    }
    #[doc = "Bits 6:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn outsrcsel2(&mut self) -> Outsrcsel2W<'_, Demd2xb0Spec> {
        Outsrcsel2W::new(self, 6)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn out1passthrough(&mut self) -> Out1passthroughW<'_, Demd2xb0Spec> {
        Out1passthroughW::new(self, 8)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn out2passthrough(&mut self) -> Out2passthroughW<'_, Demd2xb0Spec> {
        Out2passthroughW::new(self, 9)
    }
    #[doc = "Bits 10:11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn b3srcsel(&mut self) -> B3srcselW<'_, Demd2xb0Spec> {
        B3srcselW::new(self, 10)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demd2xb0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demd2xb0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demd2xb0Spec;
impl crate::RegisterSpec for Demd2xb0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demd2xb0::R`](R) reader structure"]
impl crate::Readable for Demd2xb0Spec {}
#[doc = "`write(|w| ..)` method takes [`demd2xb0::W`](W) writer structure"]
impl crate::Writable for Demd2xb0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMD2XB0 to value 0"]
impl crate::Resettable for Demd2xb0Spec {}
