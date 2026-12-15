//! Parser recursive-descent para [`GroupExpr`].
//!
//! A implementação segue as alternativas declaradas em [`GROUP_GRAMMAR`],
//! mas resolve a ambiguidade da gramática (esquerda/direita recursiva)
//! com a precedência convencional:
//!
//! 1. `⁻¹` (pós-fixo, mais apertado)
//! 2. `*` (infixo, associativo à esquerda)
//! 3. parênteses `( … )` sobrepõem ambos

use std::fmt;

use algebra_core::Group;

use crate::expr::GroupExpr;

/// Token produzido pelo lexador.
///
/// É `Copy` de propósito: assim `Parser::advance` devolve um `Token`
/// por valor, sem prender empréstimos a `self` (evita conflito com
/// chamadas subsequentes a `&mut self`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Token {
    /// Símbolo `e`: identidade do grupo.
    One,
    /// Literal inteiro (convertido em átomo do grupo pelo `atom_of`).
    Atom(u32),
    /// Operador binário `*`.
    Star,
    /// Operador unário `⁻¹` (aceita também `^-1`).
    Inv,
    /// Parêntese esquerdo.
    LParen,
    /// Parêntese direito.
    RParen,
}

/// Erros de lexação ou parsing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    /// Entrada vazia (nenhum token).
    Empty,
    /// Caractere não reconhecido pelo lexador.
    UnexpectedChar(char),
    /// Token fora do lugar esperado pelo parser.
    UnexpectedToken,
    /// Fim de entrada durante o parsing.
    UnexpectedEof,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Empty => write!(f, "entrada vazia"),
            ParseError::UnexpectedChar(c) => write!(f, "caractere inesperado: {c:?}"),
            ParseError::UnexpectedToken => write!(f, "token inesperado"),
            ParseError::UnexpectedEof => write!(f, "fim de entrada inesperado"),
        }
    }
}

impl std::error::Error for ParseError {}

/// Lexa `input` em uma sequência de tokens.
///
/// Ignora espaços em branco. Reconhece:
///
/// - `e` → [`Token::One`]
/// - inteiros não-negativos → [`Token::Atom`]
/// - `*` → [`Token::Star`]
/// - `⁻¹` (ou `^-1`) → [`Token::Inv`]
/// - `(` e `)` → parênteses
///
/// # Erros
///
/// Devolve [`ParseError::UnexpectedChar`] para caracteres fora desse
/// alfabeto e [`ParseError::UnexpectedToken`] se um número não cabe em
/// `u32`.
pub fn tokenize(input: &str) -> Result<Vec<Token>, ParseError> {
    let mut tokens = Vec::new();
    let mut chars = input.chars().peekable();

    while let Some(&c) = chars.peek() {
        match c {
            ' ' | '\t' | '\n' | '\r' => {
                chars.next();
            }
            'e' => {
                chars.next();
                tokens.push(Token::One);
            }
            '*' => {
                chars.next();
                tokens.push(Token::Star);
            }
            '(' => {
                chars.next();
                tokens.push(Token::LParen);
            }
            ')' => {
                chars.next();
                tokens.push(Token::RParen);
            }
            '⁻' => {
                chars.next();
                match chars.next() {
                    Some('¹') => tokens.push(Token::Inv),
                    _ => return Err(ParseError::UnexpectedChar('⁻')),
                }
            }
            '^' => {
                chars.next();
                if chars.next() != Some('-') || chars.next() != Some('1') {
                    return Err(ParseError::UnexpectedChar('^'));
                }
                tokens.push(Token::Inv);
            }
            c if c.is_ascii_digit() => {
                let mut buf = String::new();
                while let Some(&c) = chars.peek() {
                    if c.is_ascii_digit() {
                        buf.push(c);
                        chars.next();
                    } else {
                        break;
                    }
                }
                let n: u32 = buf.parse().map_err(|_| ParseError::UnexpectedToken)?;
                tokens.push(Token::Atom(n));
            }
            c => return Err(ParseError::UnexpectedChar(c)),
        }
    }

    Ok(tokens)
}

/// Faz o parse de `input` em uma [`GroupExpr<G>`].
///
/// `atom_of` converte o literal inteiro em um elemento do grupo `G`
/// (por exemplo, `CyclicGroup::<5>::new` para `Z/5Z`).
///
/// # Erros
///
/// Devolve o primeiro [`ParseError`] encontrado pelo lexador ou parser.
pub fn parse<G, F>(input: &str, atom_of: F) -> Result<GroupExpr<G>, ParseError>
where
    G: Group + Clone,
    F: Fn(u32) -> G,
{
    let tokens = tokenize(input)?;
    if tokens.is_empty() {
        return Err(ParseError::Empty);
    }

    let mut parser = Parser {
        tokens: &tokens,
        pos: 0,
    };
    let expr = parser.parse_expr(&atom_of)?;

    if parser.pos != tokens.len() {
        return Err(ParseError::UnexpectedToken);
    }

    Ok(expr)
}

struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<Token> {
        self.tokens.get(self.pos).copied()
    }

    fn advance(&mut self) -> Option<Token> {
        let tok = self.tokens.get(self.pos).copied()?;
        self.pos += 1;
        Some(tok)
    }

    fn parse_expr<G, F>(&mut self, atom_of: &F) -> Result<GroupExpr<G>, ParseError>
    where
        G: Group + Clone,
        F: Fn(u32) -> G,
    {
        self.parse_mul(atom_of)
    }

    fn parse_mul<G, F>(&mut self, atom_of: &F) -> Result<GroupExpr<G>, ParseError>
    where
        G: Group + Clone,
        F: Fn(u32) -> G,
    {
        let mut lhs = self.parse_postfix(atom_of)?;
        while matches!(self.peek(), Some(Token::Star)) {
            self.advance();
            let rhs = self.parse_postfix(atom_of)?;
            lhs = lhs * rhs;
        }
        Ok(lhs)
    }

    fn parse_postfix<G, F>(&mut self, atom_of: &F) -> Result<GroupExpr<G>, ParseError>
    where
        G: Group + Clone,
        F: Fn(u32) -> G,
    {
        let mut expr = self.parse_primary(atom_of)?;
        while matches!(self.peek(), Some(Token::Inv)) {
            self.advance();
            expr = expr.inv();
        }
        Ok(expr)
    }

    fn parse_primary<G, F>(&mut self, atom_of: &F) -> Result<GroupExpr<G>, ParseError>
    where
        G: Group + Clone,
        F: Fn(u32) -> G,
    {
        match self.advance() {
            Some(Token::One) => Ok(GroupExpr::One),
            Some(Token::Atom(n)) => Ok(GroupExpr::Atom(atom_of(n))),
            Some(Token::LParen) => {
                let expr = self.parse_expr(atom_of)?;
                match self.advance() {
                    Some(Token::RParen) => Ok(expr),
                    Some(_) => Err(ParseError::UnexpectedToken),
                    None => Err(ParseError::UnexpectedEof),
                }
            }
            Some(_) => Err(ParseError::UnexpectedToken),
            None => Err(ParseError::UnexpectedEof),
        }
    }
}
