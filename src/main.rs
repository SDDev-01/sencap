use std::io;
use rpassword::read_password;
mod auth;
mod scraper;

struct Credenciales{
    inicio_sesion : String,
    contrasenya : String
}

#[tokio::main]
async fn main() {
    println!("Hola! muchas gracias por usar este programa");
    println!("para este programa te pedire tu usuario y contraseña, no te preocupes, no guardare nada");
    let datos_usuario = inicio_sesion();
    let auth = auth::Auth::new(datos_usuario.inicio_sesion, datos_usuario.contrasenya);
    let datos_iniciales = auth.obtener_datos().await.unwrap();
    let scraper_inicial = scraper::Scraper::new(&datos_iniciales);
    //datos necesarios para iniciar sesion como viewstate y demas
    let datos_necesarios = scraper_inicial.login_data();
    let inicio_sesion = auth.ingresar(datos_necesarios).await.unwrap();
    //ahora consigo la redireccion en http para pasarla a https
    let scraper_secundario = scraper::Scraper::new(&inicio_sesion);
    let redireccion = scraper_secundario.extraer_redireccion();
    let url_corregida = http_a_https(redireccion);
    //acceso a la pagina web 
    let index = auth.entrar(url_corregida).await.unwrap();
    //acceso a buscar empresa
    //TODO: necesito hacer algo q si sale el mensaje de error que dice como, blablabla aqui no puedes pq ya estas buscando contrato, entonces que le diga a quien este usando el programa como "ay no puedo ayudarle sowwy :("
    let scraper_redireccion = scraper::Scraper::new(&index);
    let url_empresa = scraper_redireccion.extraer_redireccion_empresa();
    let datos_empresas = auth.entrar_redireccion(url_empresa).await.unwrap();
    
    println!("{}",datos_empresas);

}

fn inicio_sesion()->Credenciales{
    println!("===Por favor digita tu usuario===");

    let mut usuario= String::new();
    io::stdin()
            .read_line(&mut usuario)
            .expect("por favor inserta caracteres");
    let usuario = usuario.trim().to_string();

    println!("==Por favor digita tu contraseña, ten en cuenta que no se mostrara nada en pantalla==");
    let contrasenya = read_password().unwrap();

    Credenciales{
        inicio_sesion : usuario,
        contrasenya
    }
}

fn http_a_https(url:String)->String{
    if url.starts_with("http://") {
        url.replace("http", "https")
    }else {
        url
    }
}
/*
//aqui se pueden manejar errores  basicos como el de si entro mal pq pues saldra el del min del trabajo en vez del correcto, pero para despues e
fn error(url:&str,url_correcta:&str){
    if url!="url_correcta"{

    }
}
 */
