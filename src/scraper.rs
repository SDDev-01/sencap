use scraper::{Html, Selector};

pub struct Scraper{
    document : Html
}

pub struct Login{
    pub view_state : String,
    pub event_validation : String,
    pub view_state_generator : String
}

impl Scraper{
    pub fn new(html: &str)->Self{
        Scraper{
            document: Html::parse_document(html)
        }
    }

    pub fn login_data(&self)->Login{
        let view_state = self.extraer_valor("__VIEWSTATE");
        let event_validation = self.extraer_valor("__EVENTVALIDATION");
        let view_state_generator = self.extraer_valor("__VIEWSTATEGENERATOR");

        Login{
            view_state,
            event_validation,
            view_state_generator
        }
    }

    fn extraer_valor(&self, nombre:&str) -> String{
        let mut valor = String::new();

        let select = Selector::parse(&format!(r#"input[name="{}"]"#, nombre)).unwrap();

        if let Some(element) = self.document.select(&select).next() {
            valor = element.value().attr("value").unwrap().to_string();
        }

        valor
    }

    pub fn extraer_redireccion(&self) -> String{

        let select = Selector::parse(r#"a[href]"#).unwrap();
        let elemento = self.document.select(&select).next().unwrap();
        let valor = elemento.value().attr("href").unwrap().to_string();

        valor
    }

    pub fn extraer_redireccion_empresa(&self)->String{

        let select = Selector::parse(r#"a#btnBuscarEmpresa"#).unwrap();
        let elemento = self.document.select(&select).next().unwrap();
        let valor = elemento.attr("href").unwrap().to_string();

        valor
    }
}
