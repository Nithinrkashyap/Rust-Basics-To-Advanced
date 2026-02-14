
use warp::Filter;
use std::env;
use std::error::Error;
use std::fmt;
use jsonwebtoken::{encode, Header, Algorithm, EncodingKey, errors::Error as JwtError};
use chrono::{Utc, Duration};
use mongodb::{
    Client, bson::{Document, doc}, options::{ClientOptions,}
};


use once_cell::sync::Lazy;

static JWT_SECRET_PRIVATE_KEY: Lazy<String> = Lazy::new(|| {
    std::env::var("JWT_SECRET").expect("JWT_SECRET must be set")
});



#[derive(Debug)]
struct DatabaseError(mongodb::error::Error);

impl fmt::Display for DatabaseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Database error: {}", self.0)
    }
}

impl Error for DatabaseError {}

impl warp::reject::Reject for DatabaseError {}





#[derive(serde::Deserialize)]
struct SignupRequest{

   Username: String,
   Email: String,
   Password: String,

}

#[derive(serde::Serialize)]
struct SignupResponse{
    Message:String,
    User_id:Option<String>,
    UserName: String,
    Token: String
}


//flavor = "current_thread" means application runs on only 1 thread when ever we send
//requests each requests gets processed sequentially not concurrently cloning of mongoodb client is not required

//
#[tokio::main(flavor = "multi_thread", worker_threads = 4)] 
async  fn main() -> Result<(), Box<dyn std::error::Error>> {
       
    dotenv::from_path("conf/.env").ok();

    println!("JWT SECRET TOKEN IS {}",*JWT_SECRET_PRIVATE_KEY);
    let URI = env::var("MONGODB_URI").unwrap();
    println!("URI is : {:?}", URI);
    let Client_options =  ClientOptions::parse(&URI).await?;
    println!("Client options are : {:?}",Client_options);
    let client = Client::with_options(Client_options)?;
    println!("Client is {:?}",client);


    let  DB_NAME = env::var("DB_NAME").unwrap() ;
    println!("Db name is {}",DB_NAME);

    client
    .database(&DB_NAME)
    .run_command(doc! {"ping":1}, None)
    .await?;
    
    println!("Connected to the mongoodb successfully");




    let PORT = env::var("PORT").unwrap_or_else(|_| {
        return  "3000".to_string();
    }).parse::<u16>().unwrap();
    println!("Port is {:?}", PORT);
    
    let signup =  warp::path!("api" / "auth" / "signup")
     .and(warp::post())
     .and(with_db(client, DB_NAME))
     .and(warp::body::json())
     .and_then(handle_signup);

    // println!("Client is: {:?}",client);

     println!("Server is running on http://localhost::{:?}",PORT);
     warp::serve(signup)
     .run(([127,0,0,1],PORT))
     .await;

     //success with no data
    Ok(())
}

fn with_db(
    client: Client,
    DB_NAME :String,
) -> impl Filter<Extract = ((Client,String),), Error = std::convert::Infallible> +Clone {

    println!("Client in with_db is :{:?}",client);
    warp::any().map( move||{
        

            //Does'nt create different connections for the DB instead creates refernce count for the shared Connection
            //All request shares the Connection Pool
       return   (client.clone(), DB_NAME.clone()); }
    )

    }


async fn handle_signup((client, db_name): (Client, String), signup : SignupRequest)->Result<impl warp::Reply, warp::Rejection>
{
   
     let MongooDB_Name = client.database(&db_name);
     
     let Users = MongooDB_Name.collection::<Document>("Users");

    let user_doc = doc! {
        "username": &signup.Username,
        "email": &signup.Email,
        "password":&signup.Password,
        "created_at" : chrono::Utc::now(),
    };

    let result = Users.insert_one(user_doc, None).await
    .map_err( |err|{
        eprintln!("Failed to insert user: {:?}", err);
        warp::reject::custom(DatabaseError(err))
    })?;

    let User_id =result.inserted_id.as_object_id().ok_or_else(|| warp::reject::custom(DatabaseError(mongodb::error::Error::custom("Failed to get user ID"))))?.to_hex();
                        

    let Response = SignupResponse{
        Message:"User created successfully".to_string(),
        User_id: result.inserted_id.as_object_id().map(|oid| oid.to_hex()) ,
        UserName: signup.Username,
    } ;

    Ok(warp::reply::json(&Response))

}

