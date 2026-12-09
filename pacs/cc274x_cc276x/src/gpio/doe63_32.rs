#[doc = "Register `DOE63_32` reader"]
pub type R = crate::R<Doe63_32Spec>;
#[doc = "Register `DOE63_32` writer"]
pub type W = crate::W<Doe63_32Spec>;
#[doc = "Data output enable for DIO32\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio32 {
    #[doc = "1: Output enabled"]
    En = 1,
    #[doc = "0: Output disabled"]
    Dis = 0,
}
impl From<Dio32> for bool {
    #[inline(always)]
    fn from(variant: Dio32) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO32` reader - Data output enable for DIO32"]
pub type Dio32R = crate::BitReader<Dio32>;
impl Dio32R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dio32 {
        match self.bits {
            true => Dio32::En,
            false => Dio32::Dis,
        }
    }
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Dio32::En
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Dio32::Dis
    }
}
#[doc = "Field `DIO32` writer - Data output enable for DIO32"]
pub type Dio32W<'a, REG> = crate::BitWriter<'a, REG, Dio32>;
impl<'a, REG> Dio32W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Dio32::En)
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Dio32::Dis)
    }
}
#[doc = "Data output enable for DIO33\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio33 {
    #[doc = "1: Output enabled"]
    En = 1,
    #[doc = "0: Output disabled"]
    Dis = 0,
}
impl From<Dio33> for bool {
    #[inline(always)]
    fn from(variant: Dio33) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO33` reader - Data output enable for DIO33"]
pub type Dio33R = crate::BitReader<Dio33>;
impl Dio33R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dio33 {
        match self.bits {
            true => Dio33::En,
            false => Dio33::Dis,
        }
    }
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Dio33::En
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Dio33::Dis
    }
}
#[doc = "Field `DIO33` writer - Data output enable for DIO33"]
pub type Dio33W<'a, REG> = crate::BitWriter<'a, REG, Dio33>;
impl<'a, REG> Dio33W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Dio33::En)
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Dio33::Dis)
    }
}
#[doc = "Data output enable for DIO34\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio34 {
    #[doc = "1: Output enabled"]
    En = 1,
    #[doc = "0: Output disabled"]
    Dis = 0,
}
impl From<Dio34> for bool {
    #[inline(always)]
    fn from(variant: Dio34) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO34` reader - Data output enable for DIO34"]
pub type Dio34R = crate::BitReader<Dio34>;
impl Dio34R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dio34 {
        match self.bits {
            true => Dio34::En,
            false => Dio34::Dis,
        }
    }
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Dio34::En
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Dio34::Dis
    }
}
#[doc = "Field `DIO34` writer - Data output enable for DIO34"]
pub type Dio34W<'a, REG> = crate::BitWriter<'a, REG, Dio34>;
impl<'a, REG> Dio34W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Dio34::En)
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Dio34::Dis)
    }
}
#[doc = "Data output enable for DIO35\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio35 {
    #[doc = "1: Output enabled"]
    En = 1,
    #[doc = "0: Output disabled"]
    Dis = 0,
}
impl From<Dio35> for bool {
    #[inline(always)]
    fn from(variant: Dio35) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO35` reader - Data output enable for DIO35"]
pub type Dio35R = crate::BitReader<Dio35>;
impl Dio35R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dio35 {
        match self.bits {
            true => Dio35::En,
            false => Dio35::Dis,
        }
    }
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Dio35::En
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Dio35::Dis
    }
}
#[doc = "Field `DIO35` writer - Data output enable for DIO35"]
pub type Dio35W<'a, REG> = crate::BitWriter<'a, REG, Dio35>;
impl<'a, REG> Dio35W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Dio35::En)
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Dio35::Dis)
    }
}
#[doc = "Data output enable for DIO36\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio36 {
    #[doc = "1: Output enabled"]
    En = 1,
    #[doc = "0: Output disabled"]
    Dis = 0,
}
impl From<Dio36> for bool {
    #[inline(always)]
    fn from(variant: Dio36) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO36` reader - Data output enable for DIO36"]
pub type Dio36R = crate::BitReader<Dio36>;
impl Dio36R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dio36 {
        match self.bits {
            true => Dio36::En,
            false => Dio36::Dis,
        }
    }
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Dio36::En
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Dio36::Dis
    }
}
#[doc = "Field `DIO36` writer - Data output enable for DIO36"]
pub type Dio36W<'a, REG> = crate::BitWriter<'a, REG, Dio36>;
impl<'a, REG> Dio36W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Dio36::En)
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Dio36::Dis)
    }
}
#[doc = "Data output enable for DIO37\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio37 {
    #[doc = "1: Output enabled"]
    En = 1,
    #[doc = "0: Output disabled"]
    Dis = 0,
}
impl From<Dio37> for bool {
    #[inline(always)]
    fn from(variant: Dio37) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO37` reader - Data output enable for DIO37"]
pub type Dio37R = crate::BitReader<Dio37>;
impl Dio37R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dio37 {
        match self.bits {
            true => Dio37::En,
            false => Dio37::Dis,
        }
    }
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Dio37::En
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Dio37::Dis
    }
}
#[doc = "Field `DIO37` writer - Data output enable for DIO37"]
pub type Dio37W<'a, REG> = crate::BitWriter<'a, REG, Dio37>;
impl<'a, REG> Dio37W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Dio37::En)
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Dio37::Dis)
    }
}
#[doc = "Data output enable for DIO38\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio38 {
    #[doc = "1: Output enabled"]
    En = 1,
    #[doc = "0: Output disabled"]
    Dis = 0,
}
impl From<Dio38> for bool {
    #[inline(always)]
    fn from(variant: Dio38) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO38` reader - Data output enable for DIO38"]
pub type Dio38R = crate::BitReader<Dio38>;
impl Dio38R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dio38 {
        match self.bits {
            true => Dio38::En,
            false => Dio38::Dis,
        }
    }
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Dio38::En
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Dio38::Dis
    }
}
#[doc = "Field `DIO38` writer - Data output enable for DIO38"]
pub type Dio38W<'a, REG> = crate::BitWriter<'a, REG, Dio38>;
impl<'a, REG> Dio38W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Dio38::En)
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Dio38::Dis)
    }
}
#[doc = "Data output enable for DIO39\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio39 {
    #[doc = "1: Output enabled"]
    En = 1,
    #[doc = "0: Output disabled"]
    Dis = 0,
}
impl From<Dio39> for bool {
    #[inline(always)]
    fn from(variant: Dio39) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO39` reader - Data output enable for DIO39"]
pub type Dio39R = crate::BitReader<Dio39>;
impl Dio39R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dio39 {
        match self.bits {
            true => Dio39::En,
            false => Dio39::Dis,
        }
    }
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Dio39::En
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Dio39::Dis
    }
}
#[doc = "Field `DIO39` writer - Data output enable for DIO39"]
pub type Dio39W<'a, REG> = crate::BitWriter<'a, REG, Dio39>;
impl<'a, REG> Dio39W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Dio39::En)
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Dio39::Dis)
    }
}
impl R {
    #[doc = "Bit 0 - Data output enable for DIO32"]
    #[inline(always)]
    pub fn dio32(&self) -> Dio32R {
        Dio32R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Data output enable for DIO33"]
    #[inline(always)]
    pub fn dio33(&self) -> Dio33R {
        Dio33R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Data output enable for DIO34"]
    #[inline(always)]
    pub fn dio34(&self) -> Dio34R {
        Dio34R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Data output enable for DIO35"]
    #[inline(always)]
    pub fn dio35(&self) -> Dio35R {
        Dio35R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Data output enable for DIO36"]
    #[inline(always)]
    pub fn dio36(&self) -> Dio36R {
        Dio36R::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Data output enable for DIO37"]
    #[inline(always)]
    pub fn dio37(&self) -> Dio37R {
        Dio37R::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Data output enable for DIO38"]
    #[inline(always)]
    pub fn dio38(&self) -> Dio38R {
        Dio38R::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Data output enable for DIO39"]
    #[inline(always)]
    pub fn dio39(&self) -> Dio39R {
        Dio39R::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Data output enable for DIO32"]
    #[inline(always)]
    pub fn dio32(&mut self) -> Dio32W<'_, Doe63_32Spec> {
        Dio32W::new(self, 0)
    }
    #[doc = "Bit 1 - Data output enable for DIO33"]
    #[inline(always)]
    pub fn dio33(&mut self) -> Dio33W<'_, Doe63_32Spec> {
        Dio33W::new(self, 1)
    }
    #[doc = "Bit 2 - Data output enable for DIO34"]
    #[inline(always)]
    pub fn dio34(&mut self) -> Dio34W<'_, Doe63_32Spec> {
        Dio34W::new(self, 2)
    }
    #[doc = "Bit 3 - Data output enable for DIO35"]
    #[inline(always)]
    pub fn dio35(&mut self) -> Dio35W<'_, Doe63_32Spec> {
        Dio35W::new(self, 3)
    }
    #[doc = "Bit 4 - Data output enable for DIO36"]
    #[inline(always)]
    pub fn dio36(&mut self) -> Dio36W<'_, Doe63_32Spec> {
        Dio36W::new(self, 4)
    }
    #[doc = "Bit 5 - Data output enable for DIO37"]
    #[inline(always)]
    pub fn dio37(&mut self) -> Dio37W<'_, Doe63_32Spec> {
        Dio37W::new(self, 5)
    }
    #[doc = "Bit 6 - Data output enable for DIO38"]
    #[inline(always)]
    pub fn dio38(&mut self) -> Dio38W<'_, Doe63_32Spec> {
        Dio38W::new(self, 6)
    }
    #[doc = "Bit 7 - Data output enable for DIO39"]
    #[inline(always)]
    pub fn dio39(&mut self) -> Dio39W<'_, Doe63_32Spec> {
        Dio39W::new(self, 7)
    }
}
#[doc = "Data output enable for DIO 63 to 32 pins.\n\nYou can [`read`](crate::Reg::read) this register and get [`doe63_32::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`doe63_32::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Doe63_32Spec;
impl crate::RegisterSpec for Doe63_32Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`doe63_32::R`](R) reader structure"]
impl crate::Readable for Doe63_32Spec {}
#[doc = "`write(|w| ..)` method takes [`doe63_32::W`](W) writer structure"]
impl crate::Writable for Doe63_32Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DOE63_32 to value 0"]
impl crate::Resettable for Doe63_32Spec {}
