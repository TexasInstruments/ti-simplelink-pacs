#[doc = "Register `DTBCFG` reader"]
pub type R = crate::R<DtbcfgSpec>;
#[doc = "Register `DTBCFG` writer"]
pub type W = crate::W<DtbcfgSpec>;
#[doc = "SVT DTB Mux selection\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Svtsel {
    #[doc = "31: Maximum value"]
    Maximum = 31,
    #[doc = "0: Minimum value"]
    Minimum = 0,
}
impl From<Svtsel> for u8 {
    #[inline(always)]
    fn from(variant: Svtsel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Svtsel {
    type Ux = u8;
}
impl crate::IsEnum for Svtsel {}
#[doc = "Field `SVTSEL` reader - SVT DTB Mux selection"]
pub type SvtselR = crate::FieldReader<Svtsel>;
impl SvtselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Svtsel> {
        match self.bits {
            31 => Some(Svtsel::Maximum),
            0 => Some(Svtsel::Minimum),
            _ => None,
        }
    }
    #[doc = "Maximum value"]
    #[inline(always)]
    pub fn is_maximum(&self) -> bool {
        *self == Svtsel::Maximum
    }
    #[doc = "Minimum value"]
    #[inline(always)]
    pub fn is_minimum(&self) -> bool {
        *self == Svtsel::Minimum
    }
}
#[doc = "Field `SVTSEL` writer - SVT DTB Mux selection"]
pub type SvtselW<'a, REG> = crate::FieldWriter<'a, REG, 5, Svtsel>;
impl<'a, REG> SvtselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Maximum value"]
    #[inline(always)]
    pub fn maximum(self) -> &'a mut crate::W<REG> {
        self.variant(Svtsel::Maximum)
    }
    #[doc = "Minimum value"]
    #[inline(always)]
    pub fn minimum(self) -> &'a mut crate::W<REG> {
        self.variant(Svtsel::Minimum)
    }
}
#[doc = "ULL DTB Mux selection\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ullsel {
    #[doc = "31: Maximum value"]
    Maximum = 31,
    #[doc = "0: Minimum value"]
    Minimum = 0,
}
impl From<Ullsel> for u8 {
    #[inline(always)]
    fn from(variant: Ullsel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Ullsel {
    type Ux = u8;
}
impl crate::IsEnum for Ullsel {}
#[doc = "Field `ULLSEL` reader - ULL DTB Mux selection"]
pub type UllselR = crate::FieldReader<Ullsel>;
impl UllselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Ullsel> {
        match self.bits {
            31 => Some(Ullsel::Maximum),
            0 => Some(Ullsel::Minimum),
            _ => None,
        }
    }
    #[doc = "Maximum value"]
    #[inline(always)]
    pub fn is_maximum(&self) -> bool {
        *self == Ullsel::Maximum
    }
    #[doc = "Minimum value"]
    #[inline(always)]
    pub fn is_minimum(&self) -> bool {
        *self == Ullsel::Minimum
    }
}
#[doc = "Field `ULLSEL` writer - ULL DTB Mux selection"]
pub type UllselW<'a, REG> = crate::FieldWriter<'a, REG, 5, Ullsel>;
impl<'a, REG> UllselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Maximum value"]
    #[inline(always)]
    pub fn maximum(self) -> &'a mut crate::W<REG> {
        self.variant(Ullsel::Maximum)
    }
    #[doc = "Minimum value"]
    #[inline(always)]
    pub fn minimum(self) -> &'a mut crate::W<REG> {
        self.variant(Ullsel::Minimum)
    }
}
#[doc = "Selects which 3 DTB lines out of total 16 are routed to DTB pins 2 to 0.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Padsel {
    #[doc = "5: DTB\\[15:13\\] selected from the DTBL3 mux layer output"]
    Dtb15to13 = 5,
    #[doc = "4: DTB\\[14:12\\] selected from the DTBL3 mux layer output"]
    Dtb14to12 = 4,
    #[doc = "3: DTB\\[11:9\\] selected from the DTBL3 mux layer output"]
    Dtb11to9 = 3,
    #[doc = "2: DTB\\[8:6\\] selected from the DTBL3 mux layer output"]
    Dtb8to6 = 2,
    #[doc = "1: DTB\\[5:3\\] selected from the DTBL3 mux layer output"]
    Dtb5to3 = 1,
    #[doc = "0: DTB\\[2:0\\] selected from the DTBL3 mux layer output"]
    Dtb2to0 = 0,
}
impl From<Padsel> for u8 {
    #[inline(always)]
    fn from(variant: Padsel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Padsel {
    type Ux = u8;
}
impl crate::IsEnum for Padsel {}
#[doc = "Field `PADSEL` reader - Selects which 3 DTB lines out of total 16 are routed to DTB pins 2 to 0."]
pub type PadselR = crate::FieldReader<Padsel>;
impl PadselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Padsel> {
        match self.bits {
            5 => Some(Padsel::Dtb15to13),
            4 => Some(Padsel::Dtb14to12),
            3 => Some(Padsel::Dtb11to9),
            2 => Some(Padsel::Dtb8to6),
            1 => Some(Padsel::Dtb5to3),
            0 => Some(Padsel::Dtb2to0),
            _ => None,
        }
    }
    #[doc = "DTB\\[15:13\\] selected from the DTBL3 mux layer output"]
    #[inline(always)]
    pub fn is_dtb15to13(&self) -> bool {
        *self == Padsel::Dtb15to13
    }
    #[doc = "DTB\\[14:12\\] selected from the DTBL3 mux layer output"]
    #[inline(always)]
    pub fn is_dtb14to12(&self) -> bool {
        *self == Padsel::Dtb14to12
    }
    #[doc = "DTB\\[11:9\\] selected from the DTBL3 mux layer output"]
    #[inline(always)]
    pub fn is_dtb11to9(&self) -> bool {
        *self == Padsel::Dtb11to9
    }
    #[doc = "DTB\\[8:6\\] selected from the DTBL3 mux layer output"]
    #[inline(always)]
    pub fn is_dtb8to6(&self) -> bool {
        *self == Padsel::Dtb8to6
    }
    #[doc = "DTB\\[5:3\\] selected from the DTBL3 mux layer output"]
    #[inline(always)]
    pub fn is_dtb5to3(&self) -> bool {
        *self == Padsel::Dtb5to3
    }
    #[doc = "DTB\\[2:0\\] selected from the DTBL3 mux layer output"]
    #[inline(always)]
    pub fn is_dtb2to0(&self) -> bool {
        *self == Padsel::Dtb2to0
    }
}
#[doc = "Field `PADSEL` writer - Selects which 3 DTB lines out of total 16 are routed to DTB pins 2 to 0."]
pub type PadselW<'a, REG> = crate::FieldWriter<'a, REG, 3, Padsel>;
impl<'a, REG> PadselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "DTB\\[15:13\\] selected from the DTBL3 mux layer output"]
    #[inline(always)]
    pub fn dtb15to13(self) -> &'a mut crate::W<REG> {
        self.variant(Padsel::Dtb15to13)
    }
    #[doc = "DTB\\[14:12\\] selected from the DTBL3 mux layer output"]
    #[inline(always)]
    pub fn dtb14to12(self) -> &'a mut crate::W<REG> {
        self.variant(Padsel::Dtb14to12)
    }
    #[doc = "DTB\\[11:9\\] selected from the DTBL3 mux layer output"]
    #[inline(always)]
    pub fn dtb11to9(self) -> &'a mut crate::W<REG> {
        self.variant(Padsel::Dtb11to9)
    }
    #[doc = "DTB\\[8:6\\] selected from the DTBL3 mux layer output"]
    #[inline(always)]
    pub fn dtb8to6(self) -> &'a mut crate::W<REG> {
        self.variant(Padsel::Dtb8to6)
    }
    #[doc = "DTB\\[5:3\\] selected from the DTBL3 mux layer output"]
    #[inline(always)]
    pub fn dtb5to3(self) -> &'a mut crate::W<REG> {
        self.variant(Padsel::Dtb5to3)
    }
    #[doc = "DTB\\[2:0\\] selected from the DTBL3 mux layer output"]
    #[inline(always)]
    pub fn dtb2to0(self) -> &'a mut crate::W<REG> {
        self.variant(Padsel::Dtb2to0)
    }
}
#[doc = "This bit is used to enable the programmable divider on DTB\\[0\\].\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dtb0diven {
    #[doc = "1: Enable"]
    En = 1,
    #[doc = "0: Disable"]
    Dis = 0,
}
impl From<Dtb0diven> for bool {
    #[inline(always)]
    fn from(variant: Dtb0diven) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DTB0DIVEN` reader - This bit is used to enable the programmable divider on DTB\\[0\\]."]
pub type Dtb0divenR = crate::BitReader<Dtb0diven>;
impl Dtb0divenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dtb0diven {
        match self.bits {
            true => Dtb0diven::En,
            false => Dtb0diven::Dis,
        }
    }
    #[doc = "Enable"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Dtb0diven::En
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Dtb0diven::Dis
    }
}
#[doc = "Field `DTB0DIVEN` writer - This bit is used to enable the programmable divider on DTB\\[0\\]."]
pub type Dtb0divenW<'a, REG> = crate::BitWriter<'a, REG, Dtb0diven>;
impl<'a, REG> Dtb0divenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Dtb0diven::En)
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Dtb0diven::Dis)
    }
}
#[doc = "These bits are used to configure the DTB\\[0\\] divider value.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Dtb0divval {
    #[doc = "3: Divide by 16"]
    Divby16 = 3,
    #[doc = "2: Divide by 8"]
    Divby8 = 2,
    #[doc = "1: Divide by 4"]
    Divby4 = 1,
    #[doc = "0: Divide by 2"]
    Divby2 = 0,
}
impl From<Dtb0divval> for u8 {
    #[inline(always)]
    fn from(variant: Dtb0divval) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Dtb0divval {
    type Ux = u8;
}
impl crate::IsEnum for Dtb0divval {}
#[doc = "Field `DTB0DIVVAL` reader - These bits are used to configure the DTB\\[0\\] divider value."]
pub type Dtb0divvalR = crate::FieldReader<Dtb0divval>;
impl Dtb0divvalR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dtb0divval {
        match self.bits {
            3 => Dtb0divval::Divby16,
            2 => Dtb0divval::Divby8,
            1 => Dtb0divval::Divby4,
            0 => Dtb0divval::Divby2,
            _ => unreachable!(),
        }
    }
    #[doc = "Divide by 16"]
    #[inline(always)]
    pub fn is_divby16(&self) -> bool {
        *self == Dtb0divval::Divby16
    }
    #[doc = "Divide by 8"]
    #[inline(always)]
    pub fn is_divby8(&self) -> bool {
        *self == Dtb0divval::Divby8
    }
    #[doc = "Divide by 4"]
    #[inline(always)]
    pub fn is_divby4(&self) -> bool {
        *self == Dtb0divval::Divby4
    }
    #[doc = "Divide by 2"]
    #[inline(always)]
    pub fn is_divby2(&self) -> bool {
        *self == Dtb0divval::Divby2
    }
}
#[doc = "Field `DTB0DIVVAL` writer - These bits are used to configure the DTB\\[0\\] divider value."]
pub type Dtb0divvalW<'a, REG> = crate::FieldWriter<'a, REG, 2, Dtb0divval, crate::Safe>;
impl<'a, REG> Dtb0divvalW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Divide by 16"]
    #[inline(always)]
    pub fn divby16(self) -> &'a mut crate::W<REG> {
        self.variant(Dtb0divval::Divby16)
    }
    #[doc = "Divide by 8"]
    #[inline(always)]
    pub fn divby8(self) -> &'a mut crate::W<REG> {
        self.variant(Dtb0divval::Divby8)
    }
    #[doc = "Divide by 4"]
    #[inline(always)]
    pub fn divby4(self) -> &'a mut crate::W<REG> {
        self.variant(Dtb0divval::Divby4)
    }
    #[doc = "Divide by 2"]
    #[inline(always)]
    pub fn divby2(self) -> &'a mut crate::W<REG> {
        self.variant(Dtb0divval::Divby2)
    }
}
impl R {
    #[doc = "Bits 0:4 - SVT DTB Mux selection"]
    #[inline(always)]
    pub fn svtsel(&self) -> SvtselR {
        SvtselR::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 8:12 - ULL DTB Mux selection"]
    #[inline(always)]
    pub fn ullsel(&self) -> UllselR {
        UllselR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 16:18 - Selects which 3 DTB lines out of total 16 are routed to DTB pins 2 to 0."]
    #[inline(always)]
    pub fn padsel(&self) -> PadselR {
        PadselR::new(((self.bits >> 16) & 7) as u8)
    }
    #[doc = "Bit 23 - This bit is used to enable the programmable divider on DTB\\[0\\]."]
    #[inline(always)]
    pub fn dtb0diven(&self) -> Dtb0divenR {
        Dtb0divenR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bits 28:29 - These bits are used to configure the DTB\\[0\\] divider value."]
    #[inline(always)]
    pub fn dtb0divval(&self) -> Dtb0divvalR {
        Dtb0divvalR::new(((self.bits >> 28) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - SVT DTB Mux selection"]
    #[inline(always)]
    pub fn svtsel(&mut self) -> SvtselW<'_, DtbcfgSpec> {
        SvtselW::new(self, 0)
    }
    #[doc = "Bits 8:12 - ULL DTB Mux selection"]
    #[inline(always)]
    pub fn ullsel(&mut self) -> UllselW<'_, DtbcfgSpec> {
        UllselW::new(self, 8)
    }
    #[doc = "Bits 16:18 - Selects which 3 DTB lines out of total 16 are routed to DTB pins 2 to 0."]
    #[inline(always)]
    pub fn padsel(&mut self) -> PadselW<'_, DtbcfgSpec> {
        PadselW::new(self, 16)
    }
    #[doc = "Bit 23 - This bit is used to enable the programmable divider on DTB\\[0\\]."]
    #[inline(always)]
    pub fn dtb0diven(&mut self) -> Dtb0divenW<'_, DtbcfgSpec> {
        Dtb0divenW::new(self, 23)
    }
    #[doc = "Bits 28:29 - These bits are used to configure the DTB\\[0\\] divider value."]
    #[inline(always)]
    pub fn dtb0divval(&mut self) -> Dtb0divvalW<'_, DtbcfgSpec> {
        Dtb0divvalW::new(self, 28)
    }
}
#[doc = "DTB configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`dtbcfg::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dtbcfg::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DtbcfgSpec;
impl crate::RegisterSpec for DtbcfgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dtbcfg::R`](R) reader structure"]
impl crate::Readable for DtbcfgSpec {}
#[doc = "`write(|w| ..)` method takes [`dtbcfg::W`](W) writer structure"]
impl crate::Writable for DtbcfgSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DTBCFG to value 0"]
impl crate::Resettable for DtbcfgSpec {}
