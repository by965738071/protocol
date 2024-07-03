

pub fn parse<T: AsRef<str>>(xml: T) -> Package {
   let a =  quick_xml::Reader::from_str(&xml);
    parser::parse(xml.as_ref()).unwrap()
}

pub fn evaluate<'d, T: AsRef<str>>(package: &'d Document<'d>, xpath: T) -> Value<'d> {
    let evaluator = XPathEvaluator::new();
    evaluator.evaluate(package, xpath.as_ref())
}

struct XPathEvaluator<'d> {
    context: Context<'d>,
    factory: Factory,
}

impl<'d> XPathEvaluator<'d> {
    fn new() -> XPathEvaluator<'d> {
        let context = Context::new();
        //sxd_xpath::function::register_core_functions(&mut context);
        XPathEvaluator {
            context: context,
            factory: Factory::new(),
        }
    }

    fn evaluate(&self, doc: &'d Document<'d>, path: &str) -> Value<'d> {
        let root = doc.root();
        let xpath: XPath = self
            .factory
            .build(path)
            .expect("Could not compile XPath")
            .expect("No XPath was compiled");
        // let value = evaluate_xpath(doc, path).expect("XPath evaluation failed");
        // value
        xpath
            .evaluate(&self.context, root)
            .ok()
            .expect("XPath evaluation failed")
    }
}