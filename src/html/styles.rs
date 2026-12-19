use std::fmt::Write as _;

pub const SERIF: &str = "'Iowan Old Style','Palatino Linotype',Georgia,'Times New Roman',serif";
pub const SANS: &str =
    "-apple-system,BlinkMacSystemFont,'SF Pro Text','Segoe UI',Helvetica,Arial,sans-serif";
pub const MONO: &str = "ui-monospace,SFMono-Regular,Menlo,Consolas,monospace";

pub const PAPER: &str = "#faf7f0";
pub const INK: &str = "#26221e";
pub const COPY: &str = "#453f37";
pub const SOURCE: &str = "#635d54";
pub const FOOT: &str = "#726a60";
pub const PROOF: &str = "#a3361f";
pub const HAIR: &str = "#ded8cc";
pub const NOTE: &str = "#efebe1";
pub const CREST: &str = "#969188";

const NIGHT: &[(&str, &str)] = &[
    ("paper", "background-color:#1b1a17!important"),
    ("ink", "color:#f6efe3!important"),
    ("copy", "color:#dbd4c9!important"),
    ("src", "color:#bcb4a8!important"),
    ("foot", "color:#a49c90!important"),
    ("proof", "color:#ff997b!important"),
    ("fill", "background-color:#ff997b!important"),
    ("rev", "color:#1b1a17!important"),
    ("hair", "border-color:#403c36!important"),
    ("note", "background-color:#2a2823!important"),
    (
        "crest",
        "background-color:#87837b!important;background-image:linear-gradient(#87837b,#87837b)!important",
    ),
];

pub fn stylesheet(output: &mut String) {
    output.push_str(
        r"<style>
:root{color-scheme:light dark;supported-color-schemes:light dark}
table{mso-table-lspace:0pt;mso-table-rspace:0pt}
a[x-apple-data-detectors]{color:inherit!important;text-decoration:none!important}
a:hover .title,a:hover.proof,a:hover.rev,a:active{text-decoration:underline!important;text-underline-offset:3px}
a:focus{outline:2px solid currentColor;outline-offset:2px}
a.rev:focus{outline-offset:-4px}
@media only screen and (min-width:601px){
.page{padding:36px 32px!important}
.name{font-size:48px!important;line-height:52px!important}
.subject{font-size:34px!important;line-height:40px!important}
.issue{display:table-cell!important;text-align:right!important;width:32%!important;padding-top:0!important}
.issue span{display:block!important}
.head,.game,.when,.offer,.buy{display:table-cell!important}
.story{font-size:22px!important;line-height:28px!important}
.when{width:168px!important}
.date{width:88px!important}
.game{padding:0 0 0 16px!important}
.game .src{font-size:13px!important}
.buy{width:40%!important;padding:0 0 0 12px!important}
.buy table{margin-left:auto!important}
}
@media (prefers-color-scheme: dark){
",
    );
    for (role, rule) in NIGHT {
        let _result = writeln!(output, ".{role}{{{rule}}}");
    }
    output.push_str("}\n");
    for (role, rule) in NIGHT {
        let _result = writeln!(
            output,
            "[data-ogsc] .{role},[data-ogsb] .{role},[data-ogsc].{role},[data-ogsb].{role}{{{rule}}}"
        );
    }
    output.push_str("</style>\n");
}
