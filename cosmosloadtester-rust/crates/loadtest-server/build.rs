fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 编译 protobuf 文件
    tonic_build::configure()
        .build_server(true)
        .build_client(true)
        .compile(
            &["../../proto/orijtech/cosmosloadtester/v1/loadtest_service.proto"],
            &["../../proto"],
        )?;
    
    Ok(())
}

