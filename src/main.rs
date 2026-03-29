use std::io;

fn main() {
    println!("=== Calculadora de Downforce - Circuitos Famosos ===\n");

    // Escolher densidade
    let densidade_ar = escolher_densidade();

    // Criar veículo
    let peso = ler_entrada("Peso do veículo (kg): ");
    let veiculo = Veiculo { peso };

    // Criar aerofólio
    let area = ler_entrada("Área do aerofólio (m²): ");
    let cl = ler_entrada("Coeficiente de sustentação (Cl): ");
    let aerofolio = Aerofolio { area, cl };

    // Velocidade
    let velocidade = ler_entrada("Velocidade (m/s): ");

    // Calcular downforce
    let downforce_n = aerofolio.calcular_downforce(densidade_ar, velocidade);
    let downforce_kgf = downforce_n / 9.81;

    // Resultados
    println!("\n=== Resultados ===");
    println!("Densidade do ar usada: {:.3} kg/m³", densidade_ar);
    println!("Downforce gerado: {:.2} N ({:.2} kgf)", downforce_n.abs(), downforce_kgf.abs());

    let forca_total_n = veiculo.forca_gravitacional() + downforce_n.abs();
    let forca_total_kgf = forca_total_n / 9.81;
    println!(
        "Força vertical total sobre o veículo: {:.2} N ({:.2} kgf)",
        forca_total_n, forca_total_kgf
    );
}

/// Permite escolher densidade por circuito ou inserir manualmente
fn escolher_densidade() -> f64 {
    println!("Escolha a pista para estimar densidade do ar:");
    println!("1 - Nürburgring (620 m)");
    println!("2 - Le Mans (100 m)");
    println!("3 - Interlagos (800 m)");
    println!("4 - Mônaco (10 m)");
    println!("5 - Spa-Francorchamps (150 m)");
    println!("6 - Inserir densidade manualmente");

    loop {
        let escolha = ler_entrada("Digite o número da opção: ") as u32;

        match escolha {
            1 => return calcular_densidade_ar(620.0),
            2 => return calcular_densidade_ar(100.0),
            3 => return calcular_densidade_ar(800.0),
            4 => return calcular_densidade_ar(10.0),
            5 => return calcular_densidade_ar(150.0),
            6 => return ler_entrada("Digite a densidade do ar em kg/m³: "),
            _ => println!("Opção inválida. Tente novamente."),
        }
    }
}

/// Calcula a densidade do ar com base na altitude (aproximação simples)
fn calcular_densidade_ar(altitude: f64) -> f64 {
    1.225 * (-altitude / 8500.0).exp()
}

/// Struct representando o veículo
struct Veiculo {
    peso: f64, // kg
}

impl Veiculo {
    fn forca_gravitacional(&self) -> f64 {
        self.peso * 9.81 // N = m * g
    }
}

/// Struct representando o aerofólio
struct Aerofolio {
    area: f64, // m²
    cl: f64,   // coeficiente de sustentação (negativo para downforce)
}

impl Aerofolio {
    fn calcular_downforce(&self, densidade: f64, velocidade: f64) -> f64 {
        0.5 * densidade * velocidade.powi(2) * self.area * self.cl
    }
}

/// Lê entrada do usuário, garantindo número válido
fn ler_entrada(mensagem: &str) -> f64 {
    loop {
        println!("{}", mensagem);

        let mut entrada = String::new();
        io::stdin().read_line(&mut entrada).unwrap();

        match entrada.trim().parse::<f64>() {
            Ok(valor) => return valor,
            Err(_) => println!("Digite um número válido.\n"),
        }
    }
}