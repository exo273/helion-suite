use crate::{cell::CellValue, test::util::new_empty_model};

#[test]
fn catalog_reference_values() {
    let mut model = new_empty_model();
    for i in 1..=5 {
        model._set(&format!("A{i}"), &i.to_string());
        model._set(&format!("B{i}"), &(2 * i).to_string());
    }
    for (addr, v) in [
        ("E1", "-100"),
        ("E2", "110"),
        ("F1", "=DATE(2023,1,1)"),
        ("F2", "=DATE(2024,1,1)"),
        ("G1", "=RAND()"),
    ] {
        model._set(addr, v);
    }
    let cases=[
        ("AGGREGATE(9,4,A1:A5)",15.),("CORREL(A1:A5,B1:B5)",1.),("DECIMAL(\"FF\",16)",255.),
        ("ERF(1)",0.84270079295),("ERF.PRECISE(1)",0.84270079295),("ERFC(1)",0.15729920705),("ERFC.PRECISE(1)",0.15729920705),
        ("ERROR.TYPE(1/0)",2.),("HARMEAN(2,6)",3.),("IFS(FALSE,1,TRUE,2)",2.),
        ("INTERCEPT(B1:B5,A1:A5)",0.),("ISO.CEILING(-2.4)",-2.),("KURT(A1:A5)",-1.2),("LAMBDA(x,x+1)(4)",5.),
        ("LARGE(A1:A5,2)",4.),("MAXA(A1:A5)",5.),("MEDIAN(A1:A5)",3.),("MINA(A1:A5)",1.),
        // Microsoft's ODDFYIELD example publishes a percentage rounded to two decimals.
        ("ROUND(ODDFYIELD(DATE(2008,11,11),DATE(2021,3,1),DATE(2008,10,15),DATE(2009,3,1),0.0575,84.5,100,2,0),4)",0.0772),
        ("PDURATION(0.1,100,121)",2.),("RANK.AVG(3,A1:A5)",3.),("RSQ(B1:B5,A1:A5)",1.),("SHEET()",1.),
        ("SKEW(A1:A5)",0.),("SKEW.P(A1:A5)",0.),("SLOPE(B1:B5,A1:A5)",2.),("SMALL(A1:A5,2)",2.),
        ("STANDARDIZE(5,1,2)",2.),("STDEV(A1:A5)",2.5_f64.sqrt()),("STEYX(B1:B5,A1:A5)",0.),
        ("SUBTOTAL(9,A1:A5)",15.),("SUMX2MY2(A1:A5,B1:B5)",-165.),("SUMX2PY2(A1:A5,B1:B5)",275.),("SUMXMY2(A1:A5,B1:B5)",55.),
        ("SWITCH(1,1,7,0)",7.),("XIRR(E1:E2,F1:F2)",0.1),("XNPV(0.1,E1:E2,F1:F2)",0.),
        ("ABS(-2)",2.),("ACOS(1)",0.),("ACOSH(1)",0.),("ACOT(1)",std::f64::consts::FRAC_PI_4),("ACOTH(2)",3_f64.ln()/2.),
        ("ASIN(0)",0.),("ASINH(0)",0.),("ATAN(0)",0.),("ATANH(0)",0.),
        ("BESSELI(1,0)",1.266065878),("BESSELJ(1,0)",0.765197687),("BESSELK(1,0)",0.421024438),("BESSELY(1,0)",0.088256964),
        ("COS(0)",1.),("COT(PI()/4)",1.),("CSC(PI()/2)",1.),("IPMT(0.1,1,1,100)",-10.),("NPER(0.1,-110,100)",1.),
        ("PPMT(0.1,1,1,100)",-100.),("PV(0.1,1,-110)",100.),("RATE(1,-110,100)",0.1),("SEC(0)",1.),("SECH(0)",1.),
        ("SQRTPI(1)",std::f64::consts::PI.sqrt()),("VALUE(\"123.5\")",123.5),
    ];
    let strings = [
        ("BASE(255,16)", "FF"),
        ("IMCSC(PI()/2)", "1"),
        ("IMCSCH(ASINH(1))", "1"),
        ("IMDIV(6,2)", "3"),
        ("IMEXP(0)", "1"),
        ("IMLN(1)", "0"),
        ("IMLOG10(10)", "1"),
        ("IMLOG2(2)", "1"),
        ("IMPRODUCT(2,3)", "6"),
        ("IMSEC(0)", "1"),
        ("IMSECH(0)", "1"),
        ("IMSINH(0)", "0"),
        ("IMSQRT(4)", "2"),
        ("IMSUM(2,3)", "5"),
        ("ISERR(1/0)", "TRUE"),
        ("ISEVEN(4)", "TRUE"),
        ("ISFORMULA(F1)", "TRUE"),
        ("ISNA(NA())", "TRUE"),
        ("ISNONTEXT(1)", "TRUE"),
        ("ISODD(3)", "TRUE"),
        ("NOT(TRUE)", "FALSE"),
        ("VALUETOTEXT(123)", "123"),
        ("AND(G1>=0,G1<1)", "TRUE"),
    ];
    for (i, (expr, _)) in cases.iter().enumerate() {
        model._set(&format!("C{}", i + 1), &format!("={expr}"));
    }
    for (i, (expr, _)) in strings.iter().enumerate() {
        model._set(&format!("D{}", i + 1), &format!("={expr}"));
    }
    model.evaluate();
    let mut errors = Vec::new();
    for (i, (expr, expected)) in cases.iter().enumerate() {
        let actual = model.get_cell_value_by_ref(&format!("Sheet1!C{}", i + 1));
        let tolerance = if expr.starts_with("BESSEL") {
            1e-6
        } else {
            1e-8
        };
        if !matches!(actual,Ok(CellValue::Number(v)) if (v-expected).abs()<tolerance) {
            errors.push(format!("{expr}: {actual:?} != {expected}"));
        }
    }
    for (i, (expr, expected)) in strings.iter().enumerate() {
        let actual = model._get_text(&format!("D{}", i + 1));
        if actual != *expected {
            errors.push(format!("{expr}: {actual} != {expected}"));
        }
    }
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}
