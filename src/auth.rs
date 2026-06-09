use std::{time::Duration};
use reqwest::Client;
use crate::scraper::Login;

pub struct Auth{
    url_base : String,
    client : Client,
    usuario : String,
    contrasenya : String
}

impl Auth{
    pub fn new(usuario:String, contrasenya:String)->Self{

        let client = Client::builder().cookie_store(true).redirect(reqwest::redirect::Policy::none())
        .user_agent(
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) \
            AppleWebKit/537.36 (KHTML, like Gecko) \
            Chrome/120.0.0.0 Safari/537.36"
        ).timeout(Duration::from_secs(15)).build().unwrap();

        Auth{
            url_base:"https://caprendizaje.sena.edu.co".to_string(),
            client,
            usuario,
            contrasenya
        }
    }

    pub async fn obtener_datos(&self) -> Result<String, reqwest::Error>{
        let url = format!("{}/sgva/SGVA_Diseno/pag/login.aspx",self.url_base);
        let response = self.client.get(url).send().await?.text().await?;
        Ok(response)
    }

    pub async fn ingresar(&self, login:Login) -> Result<String, reqwest::Error>{
        let url = format!("{}/sgva/SGVA_Diseno/pag/login.aspx",self.url_base);
        let params = [
            ("__EVENTTARGET", ""),
            ("__EVENTARGUMENT", ""),
            ("__LASTFOCUS", ""),
            ("__VIEWSTATE", login.view_state.as_str()),
            ("__EVENTVALIDATION", login.event_validation.as_str()),
            ("__VIEWSTATEGENERATOR", login.view_state_generator.as_str()),
            ("tbLoginUsuario", self.usuario.as_str()),
            ("__tbPasswordUsuario", self.contrasenya.as_str()),
            ("DropDownList1", "Aprendiz"),
            ("ini_session_aprendiz", "Iniciar sesión"),
            ("TextBox3", ""),
            ("ADMINusername", ""),
            ("__ADMINpassword", ""),
            ("RSocial", ""),
            ("RLegal", ""),
            ("Mail", ""),
            ("Telefono", ""),
            ("Direccion", ""),
            ("acteco", "R "),
            ("Departamento", "91"),
            ("Ciudad", "65"),
            ("NIT", ""),
        ];

        let link  = self.client.post(url)
        .header("Content-Type","application/x-www-form-urlencoded")
        .header("Origin", "https://caprendizaje.sena.edu.co")
        .header("Referer","https://caprendizaje.sena.edu.co/sgva/SGVA_Diseno/pag/login.aspx")
        .form(&params);
        let response = Self::retry(link,3).await?;
        Ok(response)
    }

    // esta funcion es para volver a entrar con un nuevo link con get que no necesite de headers o alguna cosa 
    pub async fn entrar(&self, url:String) -> Result<String, reqwest::Error>{
        let peticion = self.client.get(url);
        let resultado = peticion.send().await?.text().await?;
        Ok(resultado)
    }

    // lo mismo que entrar solo que aqui modificas el url base
    pub async fn entrar_redireccion(&self, url_agregada:String) -> Result<String, reqwest::Error>{
        let url = format!("{}{}",&self.url_base,url_agregada);    
        let peticion = self.client.get(url);
        let resultado = peticion.send().await?.text().await?;
        Ok(resultado)
    }

    pub async fn retry(link:reqwest::RequestBuilder, intentos:u8)->Result<String, reqwest::Error>{
        let mut contador = 0;
        loop {
            let prueba = link.try_clone().expect("no se pudo clonar ( • ᴖ • ｡)");
            let reintentar = prueba.send().await;
            match reintentar {
                Ok(res) => return res.text().await,
                Err(e)=>{
                        contador +=1;
                        eprintln!("Intento {} fallido: {}", contador, e);
                        if contador == intentos {
                            return Err(e);
                        }
                        tokio::time::sleep(Duration::from_secs(2)).await;
                }
            }
        }
    }

}
